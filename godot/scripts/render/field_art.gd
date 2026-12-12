extends RefCounted
## Original vector scenery, rasterized once at four samples per world unit.
## All variation is local to the renderer. Never advance the world's RNG.
const SCALE := 4
var cache := {}

func _paint(w: int, h: int, art: String) -> Texture2D:
	var text := '<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d" viewBox="0 0 %d %d">%s</svg>' % [w,h,w,h,art]
	var img := Image.new()
	if img.load_svg_from_string(text,SCALE)!=OK:
		return null
	img.generate_mipmaps()
	return ImageTexture.create_from_image(img)

func meadow() -> Texture2D:
	if cache.has("grass"):
		return cache.grass
	var rng := RandomNumberGenerator.new()
	rng.seed = 719
	var art := '<rect width="256" height="256" fill="#608348"/>'
	for k in 285:
		var x := rng.randf_range(0,256)
		var y := rng.randf_range(0,256)
		var rx := rng.randf_range(4,29)
		var ry := rx*0.64
		var tint: String = ["385f40","8caa53","375c46","a6ad50"][k%4]
		for dx in [-256,0,256]:
			for dy in [-256,0,256]:
				if x+dx+rx<0 or x+dx-rx>256 or y+dy+ry<0 or y+dy-ry>256: continue
				art+='<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="#%s" opacity=".14"/>' % [x+dx,y+dy,rx,ry,tint]
	for k in 850:
		var x := rng.randf_range(1,255)
		var y := rng.randf_range(1,255)
		var s := rng.randf_range(0.3,1.2)
		art+='<g transform="translate(%.1f %.1f) scale(%.2f)">' % [x,y,s]
		if k%4==0:
			art+='<path d="M-3 0 Q0 -1 4 0 Q0 1 -3 0" fill="#314e33" opacity=".55"/><path d="M0 .3 Q-1 -2 -3 -2 Q-1 -2 0 -1 L1 -4 L1 -1 L3 -2 L1 0" fill="#a9bb65" opacity=".7"/>'
		elif k%23==0:
			art+='<path d="M0 0L1 -2" stroke="#435d32" stroke-width=".6"/><circle cx="1" cy="-2" r=".8" fill="#f1d694"/>'
		else:
			art+='<ellipse rx="1.2" ry=".46" fill="#acc173" opacity=".48"/>'
		art+='</g>'
	cache.grass = _paint(256,256,art)
	return cache.grass

func tree(species: String, season: String, variant: int) -> Texture2D:
	var key := species+season+str(variant)
	if cache.has(key):
		return cache[key]
	var rng := RandomNumberGenerator.new()
	rng.seed = key.hash()
	var pine := species in ["pine","yew"]
	var col := Color("347352") if pine else Color("659145")
	if species=="birch": col=Color("88a74c")
	if species=="willow": col=Color("62935d")
	if season=="_autumn": col=Color("b96535") if variant%2==0 else Color("c99938")
	var trunk := "ebdac0" if species=="birch" else "80593e"
	var art := '<path d="M19 63 Q24 54 22 38 L14 27 L23 34 L25 14 L27 38 L36 28 L27 44 Q26 56 31 63 L25 61 Z" stroke="#352c27" stroke-width="1.3" fill="#%s"/>'%trunk
	if pine:
		for k in 6:
			var tint := col.darkened(0.35-k*0.06)
			art+='<g transform="translate(24 %d) scale(%.2f)">'%[51-6*k,1.0-k*0.12]
			art+='<path d="M-21 0Q-11 -5 0 -28Q10 -6 21 0L10 -2L16 3L2 0L-4 5L-4 0L-14 4L-11 -1Z" fill="#%s" stroke="#213e36" stroke-width="1.3"/>'%tint.to_html(false)
			art+='<path d="M-17 -2L0 -23L-5 -5L-6 -10Z" fill="#%s"/></g>'%("e3e7d8" if season=="_winter" else tint.lightened(0.23).to_html(false))
	else:
		for k in 28:
			var angle := k*2.4
			var radius := 15.0*sqrt(1.0-k/28.0)
			var x := 24+cos(angle)*radius
			var y := 24+sin(angle)*radius*1.11
			if season=="_winter":
				art+='<path d="M24 38L%.1f %.1fL%.1f %.1f" stroke="#503f36" stroke-width="1.3" fill="none"/>'%[x,y,x+2,y-5]
				continue
			var tone := col.darkened(clampf((y+x-42)*0.012,0,0.4)).lightened(k*0.005)
			var r := rng.randf_range(5.8,8.5)
			art+='<circle cx="%.1f" cy="%.1f" r="%.1f" fill="#%s" stroke="#2c5034" stroke-width=".65"/>'%[x,y,r,tone.darkened(0.28).to_html(false)]
			art+='<circle cx="%.1f" cy="%.1f" r="%.1f" fill="#%s"/>'%[x-0.6,y-1.5,r*0.85,tone.to_html(false)]
			for b in 5:
				art+='<ellipse cx="%.1f" cy="%.1f" rx="1.4" ry=".78" fill="#%s"/>'%[x+rng.randf_range(-4,3),y+rng.randf_range(-5,1),tone.lightened(0.20).to_html(false)]
	cache[key]=_paint(48,64,art)
	return cache[key]

# Images in the common 32-unit item and furniture frame. Named materials
# with their own art keep that provenance on the ground and in the hand.
const ART := {
	"bark_shelter": (
		'<path d="M2 27L4 10L22 5L30 23L14 30Z" fill="#392725" stroke="#251e22" stroke-width="1.4"/>'
		+ '<path d="M4 25L10 23L16 27L9 28Z" fill="#b38a57"/><path d="M4 26L10 24L13 26" stroke="#e0bf83" fill="none"/>'
		+ '<g stroke="#31201d" stroke-width=".9" stroke-linejoin="round">'
		+ '<path d="M3 9L21 4L30 21L14 28Z" fill="#643d2e"/>'
		+ '<path d="M10 20L18 17L21 23L13 27ZM18 17L26 14L30 21L21 24Z" fill="#946043"/>'
		+ '<path d="M7 14L12 12L16 19L11 22ZM12 12L19 10L23 17L16 20ZM19 10L24 8L28 15L23 18Z" fill="#b37b52"/>'
		+ '<path d="M3 9L12 6L16 13L8 16ZM12 6L21 4L25 10L16 14Z" fill="#c69669"/></g>'
		+ '<path d="M7 10L11 9M16 8L20 7M15 15L18 14M22 13L24 12M22 20L25 19M13 23L17 21" stroke="#edbd87" stroke-width=".8"/>'
		+ '<path d="M2 28L5 6M2 9L23 3M4 8L15 29M21 5L31 23" stroke="#372220" stroke-width="2.7" stroke-linecap="round" fill="none"/>'
		+ '<path d="M2 27L5 6M2 9L23 3M4 8L15 29M21 5L31 23" stroke="#ae7544" stroke-width="1.2" fill="none"/>'
		+ '<path d="M3 7L6 10M4 6L7 9M19 4L22 6M20 3L23 5" stroke="#edd09b" stroke-width=".9"/>'
	),
	"log": '<g transform="rotate(-18 16 16)" stroke="#412d29"><rect x="4" y="9" width="26" height="14" rx="5" fill="#774633" stroke-width="2"/><path d="M9 11 H26L29 14H8" fill="#bd8151" stroke="none"/><path d="M7 17L21 15L28 16M10 20L23 19" fill="none"/><ellipse cx="8" cy="16" rx="5" ry="7" fill="#ebb77b" stroke-width="1.6"/><ellipse cx="8" cy="16" rx="2.5" ry="4" fill="none" stroke="#9b5f39"/><path d="M6 22L8 17" /></g>',
	"stone_block": '<g stroke="#293141" stroke-width="1.45" stroke-linejoin="round"><path d="M3 10L12 5L29 8V22L20 28L3 24Z" fill="#666d7a"/><path d="M3 10L20 13V28L3 24Z" fill="#91969c"/><path d="M3 10L12 5L29 8L20 13Z" fill="#d2d3c6"/></g><path d="M5 13L13 14M6 15L8 15" stroke="#c0c2bd"/>',
	"bucket": '<g stroke="#382826" stroke-width="1.6"><path d="M6 12H26L23 28H9Z" fill="#ac764b"/><ellipse cx="16" cy="12" rx="10" ry="4" fill="#604537"/><path d="M6 14C5 -2 28 -2 26 14" fill="none"/><path d="M12 16L13 27M19 16V27" stroke-width="1"/><path d="M7 18Q16 21 25 18M8 24Q16 27 24 24" stroke="#403f40" stroke-width="2.5"/></g>',
	"vessel": '<path d="M11 6H21L20 10C32 17 27 24 22 28H10C4 22 2 16 12 10Z" fill="#b65d43" stroke="#472f2e" stroke-width="2"/><path d="M7 17Q16 20 25 17L25 21Q16 25 7 21Z" fill="#f2d998"/><ellipse cx="16" cy="6" rx="6" ry="2" fill="#4b3431" stroke="#df8c56" stroke-width="1.6"/>',
	"plank": '<g stroke="#4b352b" stroke-width="1.5"><path d="M3 14L27 9L29 19L5 25Z" fill="#865038"/><path d="M3 9L27 6L29 14L5 19Z" fill="#d59a61"/><path d="M6 13L19 10M16 14L26 11M14 20L25 17" stroke-width=".9"/></g>',
	"well": '<g stroke="#302c31" stroke-width="1.35"><path d="M3 19Q16 12 29 19L28 27Q16 34 4 27Z" fill="#868789"/><path d="M4 24Q16 30 28 24M10 24V29M22 24V29M16 24V27" fill="none"/><ellipse cx="16" cy="19" rx="13" ry="5" fill="#ccc4ad"/><ellipse cx="16" cy="19" rx="9" ry="3.1" fill="#365462"/><path d="M5 18V5H27V18H24V8H8V18Z" fill="#99603c"/><path d="M16 7V18"/><path d="M2 8L7 2H25L30 8Z" fill="#b26940"/></g><path d="M6 6H26" stroke="#eca765"/>',
	"crate": '<g stroke="#4a3027" stroke-linejoin="round"><rect x="3" y="6" width="26" height="23" rx="2" fill="#895133" stroke-width="2"/><path d="M11 8V27M20 8V27"/><path d="M5 9V26H27V9ZM5 9L27 26" stroke-width="3" fill="none" stroke="#d6995c"/><path d="M3 6L8 2H25L29 6Z" fill="#edb16c"/></g>',
}
func prop(key: String) -> Texture2D:
	if not ART.has(key): return null
	if not cache.has(key): cache[key] = _paint(32,32,ART[key])
	return cache[key]

func wall(wood: bool) -> Texture2D:
	var key := "timber" if wood else "masonry"
	if cache.has(key): return cache[key]
	var art := '<rect width="32" height="32" fill="#312c30"/>'
	if wood:
		for k in 3:
			art+='<g transform="translate(0 %d)"><rect y=".5" width="32" height="9.7" rx="1.1" fill="#764731"/><path d="M0 2H32V5Q21 3 19 5T0 4Z" fill="#a76a42"/><path d="M0 1H32" stroke="#cf9365"/><path d="M0 7Q9 6 13 7T32 7" fill="none" stroke="#5f392f" stroke-width=".65"/></g>'%(k*11)
		art+='<ellipse cx="13" cy="14" rx="3.5" ry="1.4" fill="#663c2c"/><ellipse cx="13" cy="14" rx="1.9" ry=".7" fill="#bf8551"/>'
	else:
		for y in 4:
			for x in range(-1,2):
				art+='<g transform="translate(%d %d)"><rect width="15.2" height="7.4" rx="1.5" fill="#747785"/><path d="M1 5V2Q1 1 2 1H14" stroke="#a1a4a8" stroke-width=".85" fill="none"/><path d="M3 6H14" stroke="#555768"/></g>'%[x*16+(y%2)*8,y*8]
	cache[key]=_paint(32,32,art)
	return cache[key]
