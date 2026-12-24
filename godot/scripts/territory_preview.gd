extends RefCounted
## The wizard's picture of a territory (#560): the territory the world will be made on, seen from
## above at one pixel a tile, in the colours the main view draws it with. Each ground, water
## and tree colour is the average of the sheet world_view.gd and entity_layer.gd draw (the
## flat colour world_view.gd falls back on where a sheet is missing), and each tile is lit
## from the north-west by the lie of the land. The red mark is where the portal opens.

const WorldView := preload("res://scripts/world_view.gd")
const EntityLayer := preload("res://scripts/render/entity_layer.gd")
const PORTAL := Color(0.95, 0.35, 0.25)

var assets
## Sheet path -> its average colour, worked out once.
var _colours := {}

func _init(p_assets = null) -> void:
	assets = p_assets if p_assets != null else preload("res://scripts/assets.gd").new()

## The average colour of a sheet's drawn pixels, or `fallback` when there is no sheet.
func colour_of(path: String, fallback: Color) -> Color:
	if _colours.has(path):
		return _colours[path]
	var c := fallback
	var t: Texture2D = assets.optional(path)
	if t != null:
		var img := t.get_image()
		if img != null:
			if img.is_compressed():
				img.decompress()
			c = _average(img, fallback)
	_colours[path] = c
	return c

static func _average(img: Image, fallback: Color) -> Color:
	var sum := Vector3.ZERO
	var n := 0.0
	# Every other pixel each way is plenty for an average, and keeps a wide sheet quick.
	for y in range(0, img.get_height(), 2):
		for x in range(0, img.get_width(), 2):
			var p := img.get_pixel(x, y)
			if p.a < 0.5:
				continue
			sum += Vector3(p.r, p.g, p.b)
			n += 1.0
	if n == 0.0:
		return fallback
	sum /= n
	return Color(sum.x, sum.y, sum.z)

func _ground_colour(tile: int) -> Color:
	var flags := (tile >> 24) & 0xff
	if flags & 2:
		return colour_of("terrain/deep_water.png", WorldView.FALLBACK["water"].darkened(0.25))
	if flags & 1:
		return colour_of("terrain/water.png", WorldView.FALLBACK["water"])
	var fam: String = WorldView.FAMILY.get(tile & 0xffff, "soil")
	return colour_of("terrain/%s.png" % fam, WorldView.FALLBACK.get(fam, WorldView.FALLBACK["soil"]))

## The crown seen from above where a grown tree stands, else null.
func _canopy(kind: int, x: int, y: int):
	if kind <= 0 or kind > WorldView.PLANT_KIND.size():
		return null
	var name: String = WorldView.PLANT_KIND[kind - 1]
	if name == "tree":
		# The generic tree is drawn as one of three species by its own visual seed, which the
		# preview does not carry: any of the three by place.
		name = EntityLayer.TREE_SPECIES[(x * 7 + y * 13) % EntityLayer.TREE_SPECIES.size()]
	elif not name in EntityLayer.TREE_KINDS:
		return null
	return colour_of("plants/%s_2.png" % name, Color(0.16, 0.30, 0.14))

## The picture of a preview from SimHost.territory_preview / territory_preview_take.
func image(p: Dictionary) -> Image:
	var w: int = int(p["width"])
	var h: int = int(p["height"])
	var tiles: PackedInt32Array = p["tiles"]
	var heights: PackedInt32Array = p["heights"]
	var plants: PackedByteArray = p["plants"]
	var data := PackedByteArray()
	data.resize(w * h * 3)
	for y in h:
		for x in w:
			var i := y * w + x
			var c := _ground_colour(tiles[i])
			var crown = _canopy(plants[i], x, y)
			if crown != null:
				c = crown
			# Lit from the north-west: a step up from that neighbour catches the light, a step
			# down is in its shadow.
			var dz := heights[i] - heights[maxi(y - 1, 0) * w + maxi(x - 1, 0)]
			if dz > 0:
				c = c.lightened(minf(0.08 * dz, 0.24))
			elif dz < 0:
				c = c.darkened(minf(0.12 * -dz, 0.36))
			data[i * 3] = c.r8
			data[i * 3 + 1] = c.g8
			data[i * 3 + 2] = c.b8
	var img := Image.create_from_data(w, h, false, Image.FORMAT_RGB8, data)
	var f: Vector3i = p["founding"]
	for dy in range(-2, 3):
		for dx in range(-2, 3):
			if absi(dx) + absi(dy) <= 2:
				img.set_pixel(clampi(f.x + dx, 0, w - 1), clampi(f.y + dy, 0, h - 1), PORTAL)
	return img

## Keep the survey at native resolution for queries. This display copy adds
## individual crowns and a ring centred on the same founding tile.
func relief(p: Dictionary) -> Image:
	var w := int(p.width)
	var h := int(p.height)
	var plants: PackedByteArray = p.plants
	var ground := p.duplicate()
	var bare := PackedByteArray()
	bare.resize(plants.size())
	ground.plants = bare
	var img := image(ground)
	var unit := 8
	img.resize(w*unit,h*unit,Image.INTERPOLATE_CUBIC)
	for i in plants.size():
		if not plants[i]: continue
		var x := i%w
		var y := i/w
		var color = _canopy(plants[i],x,y)
		if color == null: continue
		var cx := x*unit+4
		var cy := y*unit+4
		for dy in range(-4,5):
			for dx in range(-4,5):
				var r := dx*dx+dy*dy
				if r<=15:
					var c: Color = color.lerp(Color("245438"),0.55)
					if r>10: c=c.darkened(0.36)
					elif dx+dy<0: c=c.lightened(0.29)
					img.set_pixel(cx+dx,cy+dy,c)
	var f: Vector3i = p.founding
	for y in range(-25,26):
		for x in range(-25,26):
			var d := sqrt(float(x*x+y*y))
			if d<11 or (d>15 and d<24):
				var marker := PORTAL if d<11 else (Color("f8deb1") if d>17 and d<22 else Color("332b29"))
				img.set_pixel(clampi(f.x*unit+4+x,0,w*unit-1),clampi(f.y*unit+4+y,0,h*unit-1),marker)
	return img
