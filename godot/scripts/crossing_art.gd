extends Control
## A landscape for the opening page. Drawn entirely in canvas coordinates.
## The illustration has no knowledge of who survived the crossing.

func _ready() -> void:
	clip_contents = true
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	resized.connect(queue_redraw)

func _ridge(rng: RandomNumberGenerator, base: float, rise: float, colour: Color, trees: bool) -> void:
	var outline := PackedVector2Array([Vector2(0, size.y)])
	var heights := PackedFloat32Array()
	for i in 49:
		var t := i / 48.0
		var y := size.y * (base - rise * (0.35 + 0.34 * cos(t * 17.0) + 0.65 * rng.randf()))
		y += size.y * rise * 0.72 * exp(-pow((t-0.76)*11, 2))
		heights.append(y)
		outline.append(Vector2(t * size.x, y))
	outline.append(size)
	draw_colored_polygon(outline, colour)
	if not trees:
		return
	for i in 215:
		var t := rng.randf_range(0.32,0.999)
		var u := t*48
		var y := lerpf(heights[int(u)],heights[int(u)+1],fmod(u,1))
		var h := rng.randf_range(7,40) * (0.35 + absf(t-0.76)*3)
		if t > 0.94:
			h *= 2.4
		for j in 3:
			var tip := Vector2(t*size.x,y-h+j*h*0.24)
			var span := h*(0.11+j*0.04)
			draw_colored_polygon(PackedVector2Array([tip,tip+Vector2(-span,h*0.55),tip+Vector2(span,h*0.55)]),colour)

func _draw() -> void:
	if size.x < 1 or size.y < 1:
		return
	var rng := RandomNumberGenerator.new()
	rng.seed = 417
	var gate := size*Vector2(0.76,0.51)
	var radius := size.y*0.295
	for y in 120:
		var t := y/120.0
		draw_rect(Rect2(0,size.y*t,size.x,ceilf(size.y/120.0)+1),Color("143348").lerp(Color("ecb675"),pow(t,1.6)))
	for i in 100:
		draw_circle(Vector2(rng.randf()*size.x,rng.randf()*size.y*0.48),rng.randf_range(0.4,1.5),Color("fff0beaa"))
	for i in 50:
		draw_circle(gate, radius*(3.2-i*0.047),Color("ffc37606"),true,-1,true)
	_ridge(rng,0.66,0.31,Color("436071"),false)
	_ridge(rng,0.76,0.23,Color("30495a"),false)
	_ridge(rng,0.83,0.135,Color("1b3542"),true)
	for i in 35:
		draw_circle(gate,radius*(1.26-i*0.038),Color("f8bb6415"),true,-1,true)
	draw_circle(gate,radius*0.92, Color("103e52"))
	for i in 28:
		draw_circle(gate+Vector2(0,i*1.4),radius*(0.92-i*0.022),Color("4fffe613"),true,-1,true)
	for r in [0.94,1.0,1.15]:
		draw_arc(gate,radius*r,0,TAU,128,Color("ffdfa0"),2.6 if r==1.0 else 1.0,true)
	for i in 56:
		var angle := TAU*i/56.0
		var normal := Vector2.from_angle(angle)
		var at := gate + normal*radius*1.08
		if i%8 == 0:
			draw_circle(at,3.7,Color("ffdc92"),true,-1,true)
			draw_circle(at,1.9,Color("fff6dd"),true,-1,true)
		else:
			draw_line(at-normal*3,at+normal*3,Color("f9e5b5"),1,true)
	var ground := Color("0c1e29")
	_ridge(rng,0.94,0.13,ground,true)
	draw_circle(gate+Vector2(0,radius*4.65),radius*3.84,ground)
	for i in 3:
		var pos := gate+Vector2((i-1)*34,radius*0.90+absf(i-1)*5)
		var h := [38.0,49.0,33.0][i] as float
		draw_circle(pos-Vector2(0,h),h*0.135,ground,true,-1,true)
		draw_colored_polygon(PackedVector2Array([pos+Vector2(-5,-h*0.91),pos+Vector2(6,-h*0.91),pos+Vector2(14,0),pos-Vector2(14,0)]),ground)
		draw_line(pos+Vector2(-5,-h*0.88),pos+Vector2(-9,-h*0.41),Color("e6ac6d"),1.5,true)
	var width := ceili(size.x*0.68)
	for i in width:
		var t := float(i)/width
		draw_rect(Rect2(i,0,1,size.y),Color(0.055,0.13,0.17,1.0-smoothstep(0.42,1.0,t)))
