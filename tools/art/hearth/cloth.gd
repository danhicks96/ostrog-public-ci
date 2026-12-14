extends RefCounted
## Original miniature material swatches. Coordinates follow the bones rather
## than the screen. One small mip chain per material, shared by every actor.
static var swatches := {}

static func texture(kind: String) -> Texture2D:
	if swatches.has(kind):
		return swatches[kind]
	const N := 128
	var img := Image.create(N,N,false,Image.FORMAT_RGBA8)
	var rng := RandomNumberGenerator.new()
	rng.seed = 7521
	for y in N:
		for x in N:
			var u := x/float(N)
			var v := y/float(N)
			var fleck := rng.randf_range(-0.20,0.20)
			var pigment := fleck
			match kind:
				"linen":
					# Broken herringbone threads with larger gathered folds.
					var fold := sin(u*24+v*2+sin(v*6)*0.65)
					var thread := sin(v*99+absf(fposmod(u*8,2)-1)*5)
					pigment += 0.23*fold+0.13*thread+0.09*sin(u*113)
					if v>0.77:
						pigment += 0.32 if v<0.80 or v>0.93 else -0.46
				"wool":
					pigment += 0.24*sin(v*33+u*5+sin(u*9))+0.18*cos((u+v)*55)
				"stone":
					var grain := sin(u*32+sin(v*13)+v*16)
					pigment += 0.12*grain+0.12*sin(u*9+v*16)
					if grain>0.96: pigment -= 0.44
				"fur":
					var lock := sin(v*62-u*16+sin(u*15+v*8)*3+sin(v*19)*2)
					pigment += 0.11*lock+0.11*sin(v*157-u*47)+0.14*cos(u*18+v*5)
				"bark":
					pigment += 0.31*sin(v*46+sin(u*9))+0.18*sin(v*115-u*10)
			var tint := Color("ffe0a1") if pigment>0 else Color("391829")
			img.set_pixel(x,y,Color(tint,clampf(absf(pigment)*0.88,0,0.74)))
	img.generate_mipmaps()
	swatches[kind] = ImageTexture.create_from_image(img)
	return swatches[kind]
