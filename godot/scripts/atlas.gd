extends Control
## A region is a real cell in the drainage map. The same transform drives
## the relief, cursor, landing pin and route back to the territory generator.
signal picked(region: int)
signal surveyed(region: int)
const PALETTE := ["154159","449aa3","e4ece5","b1b995","557c66","418166","92ac60","bfad68","dba967","c99751","26715b","578171","ad9983"]
var side := 0
var source_seed := -1
var data := PackedByteArray()
var relief: Texture2D
var mask: Texture2D
var markers: Texture2D
var selected := -1
var hovered := -1
var zoom := 1.0
var offset := Vector2.ZERO
var shading := false
var dragging := false

func _init() -> void:
	custom_minimum_size = Vector2(584,584)
	size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	clip_contents = true
	mouse_default_cursor_shape = Control.CURSOR_CROSS
	mouse_exited.connect(func(): dragging = false; _hover(-1))

func chart(seed_v: int, n: int, raw: PackedByteArray, place: int) -> void:
	selected = place
	queue_redraw()
	if seed_v == source_seed and side == n and relief != null:
		return
	markers = null
	side = n
	data = raw
	source_seed = seed_v
	reset_view()
	var img := Image.create(n,n,false,Image.FORMAT_RGB8)
	var tint := Image.create(n,n,false,Image.FORMAT_RGBA8)
	var colors: Array[Color] = []
	for c in PALETTE:
		colors.append(Color(c))
	for y in n:
		for x in n:
			var i := (x+y*n)*4
			var biome := data[i]
			var h := data[i+1]
			var dx := data[maxi(i-4,0)+1] - data[mini(i+4,data.size()-4)+1] if x>0 and x<n-1 else 0
			var dy := data[i-4*n+1] - data[i+4*n+1] if y>0 and y<n-1 else 0
			var c := colors[biome]
			if biome == 0:
				c = Color("10263e").lerp(Color("3b9b9c"), pow(clampf(h/135.0,0,1),2))
			elif biome == 12:
				c = c.lerp(Color("fff6dd"),clampf((h-176)*0.018,0,1))
			elif data[i+2]:
				c = Color("60c6d4")
			var shade := clampf(float(dx+dy)*(0.003 if biome==0 else 0.017),-0.42,0.38)
			img.set_pixel(x,y,c.lightened(maxf(shade,0)).darkened(maxf(-shade,0)))
			tint.set_pixel(x,y,Color(0.05,0.08,0.14,0.72) if data[i+3]==0 else Color(0.87,0.87,0.44,0.12))
	img.resize(n*4,n*4,Image.INTERPOLATE_CUBIC)
	relief = ImageTexture.create_from_image(img)
	mask = ImageTexture.create_from_image(tint)

func reset_view() -> void:
	offset = Vector2.ZERO
	zoom = 1.0
	_hover(-1)
	queue_redraw()

func cell() -> float:
	return size.x * zoom / side

func locate(point: Vector2) -> int:
	if side == 0 or not Rect2(Vector2.ZERO,size).has_point(point):
		return -1
	var grid := (point-offset)/cell()
	return clampi(floori(grid.y),0,side-1)*side + clampi(floori(grid.x),0,side-1)

func center_of(index: int) -> Vector2:
	return offset + (Vector2(index%side,floori(float(index)/side))+Vector2(0.5,0.5))*cell()

func magnify(point: Vector2, factor: float) -> void:
	var old := zoom
	zoom = clampf(old*factor,1.0,12.0)
	_pan((point-offset)*(1.0-zoom/old))
	_hover(locate(point))

func _pan(delta: Vector2) -> void:
	offset = (offset+delta).clamp(size*(1.0-zoom),Vector2.ZERO)
	queue_redraw()

func _hover(index: int) -> void:
	if hovered != index:
		hovered = index
		surveyed.emit(index)
		queue_redraw()

func _gui_input(event: InputEvent) -> void:
	if side == 0:
		return
	if event is InputEventMouseMotion:
		if dragging:
			_pan(event.relative)
		_hover(locate(event.position))
	elif event is InputEventMouseButton:
		if event.button_index in [MOUSE_BUTTON_RIGHT,MOUSE_BUTTON_MIDDLE]:
			dragging = event.pressed
		elif event.pressed:
			match event.button_index:
				MOUSE_BUTTON_WHEEL_UP: magnify(event.position,1.4)
				MOUSE_BUTTON_WHEEL_DOWN: magnify(event.position,1.0/1.4)
				MOUSE_BUTTON_LEFT: picked.emit(locate(event.position))
		accept_event()

## Detail view keeps the actual square drainage cells. Symbols describe
## the biome, with a separate mark when a river crosses the region.
func _terrain(r: float) -> void:
	var first := Vector2i(-offset/r)
	var count := ceili(size.x/r)+1
	for y in range(first.y,mini(first.y+count,side)):
		for x in range(first.x,mini(first.x+count,side)):
			var id := y*side+x
			var p := center_of(id)
			var kind := data[id*4]
			var ink := Color(0.08,0.18,0.20,0.58)
			var light := Color(0.95,0.94,0.75,0.70)
			var u := r*0.28
			if data[id*4+2]:
				draw_circle(p,u*0.36,Color("a3e6ed"),true,-1,true)
				continue
			match kind:
				12:
					draw_colored_polygon([p+Vector2(-u,u*0.6),p+Vector2(0,-u),p+Vector2(u,u*0.6)],ink)
					draw_colored_polygon([p+Vector2(-u*0.55,0),p+Vector2(0,-u),p+Vector2(u*0.55,0),p],light)
				4,5,10:
					for d in [-1,1]:
						var stem := p+Vector2(d*u*0.43,u*(0.16 if d==1 else -0.16))
						draw_line(stem,stem+Vector2(0,u*0.77),ink,1.5,true)
						if kind==4:
							draw_colored_polygon([stem+Vector2(-u*0.6,u*0.36),stem+Vector2(0,-u),stem+Vector2(u*0.6,u*0.36)],ink)
						else:
							draw_circle(stem-Vector2(0,u*0.22),u*0.58,ink,true,-1,true)
				0,1:
					if (x+3*y)%4==0:
						draw_polyline([p+Vector2(-u,0),p+Vector2(-u*0.4,-1.5),p+Vector2(u*0.4,1.5),p+Vector2(u,0)],Color(0.62,0.91,1,0.45),1,true)
				6,7,9,11:
					if (x+y)%3==0 or kind==11:
						for d in [-1,0,1]:
							draw_line(p+Vector2(0,u*0.4),p+Vector2(d*u*0.6,-u*(0.77-absf(d)*0.4)),ink,1.2,true)

func _draw() -> void:
	if not relief:
		return
	var area := Rect2(offset,size*zoom)
	draw_texture_rect(relief,area,false)
	if cell()>16:
		_terrain(cell())
	if shading:
		draw_texture_rect(mask,area,false)
	if markers:
		draw_texture_rect(markers,area,false)
	var gold := Color("ffd685")
	var ink := Color("142637")
	var r := cell()
	if r>12:
		for k in range(side+1):
			draw_line(Vector2(offset.x+k*r,0),Vector2(offset.x+k*r,size.y),Color(0.95,1,1,0.16),1,true)
			draw_line(Vector2(0,offset.y+k*r),Vector2(size.x,offset.y+k*r),Color(0.95,1,1,0.16),1,true)
	if hovered>=0:
		var color := Color("ecfbba") if data[hovered*4+3] else Color("ff9176")
		draw_rect(Rect2(center_of(hovered)-Vector2.ONE*r*0.5,Vector2.ONE*r),color,false,1.6,true)
	if selected >= 0 and selected < side * side:
		var pin := center_of(selected)
		for width in [5,2]:
			var color := ink if width==5 else gold
			draw_arc(pin,10,0,TAU,48,color,width,true)
			for k in 4:
				var d := Vector2.RIGHT.rotated(k*PI/2)
				draw_line(pin+d*10,pin+d*16,color,width,true)
		draw_circle(pin,3,Color.WHITE,true,-1,true)
	draw_rect(Rect2(Vector2.ZERO,size),Color("688381"),false,2)
	var rose := Vector2(size.x-34,42)
	draw_circle(rose,23,Color(0.04,0.11,0.14,0.62),true,-1,true)
	draw_arc(rose,20,0,TAU,64,gold,1,true)
	for i in 8:
		var d := Vector2.UP.rotated(PI*i/4)
		draw_colored_polygon([rose-d.orthogonal()*3,rose+d*(17 if i%2==0 else 9),rose+d.orthogonal()*3], gold if i==0 else Color("b7cec3"))
	draw_string(ThemeDB.fallback_font,rose+Vector2(-5,-24),"N",HORIZONTAL_ALIGNMENT_LEFT,-1,12,gold)
