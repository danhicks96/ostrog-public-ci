extends Node2D
## Jointed figures drawn in world units. The simulation owns the pose, step,
## age, clothes, anatomy and actual cargo. Presentation never edits inventory.
const INK := Color("23232e")
const BRASS := Color("ffc979")
const HIDE := Color("654234")
const LINEN := Color("ede3c4")
var row: PackedInt32Array
var plan := ""
var body := ""
var hairy := true
var skin: Color
var cloth: Color
var hair: Color
var pose := 0
var facing := 0
var phase := 0.0
var lift := 1.0
var held: Texture2D
var implement: Texture2D
var last_frame := -1
var hand := Vector2.ZERO

func _palette(swaps: Dictionary, key: String, index: int) -> Color:
	var targets: Array = swaps[key].targets
	return Color(targets[index % targets.size()][2])

func dress(a: PackedInt32Array, i: int, art: Dictionary, swaps: Dictionary) -> void:
	row = a.slice(i,i+25)
	plan = art.get("plan","biped")
	body = art.get("body","human")
	hairy = art.get("hair",true)
	skin = _palette(swaps,"skin",row[7])
	hair = _palette(swaps,"hair",row[9])
	cloth = _palette(swaps,"cloth",row[11])
	pose = row[15]
	facing = row[5]%4
	var height := 1.0
	if plan=="small_biped" or plan=="digitigrade_tail": height = 0.78
	if plan=="huge_biped": height = 1.42
	if body in ["hollin","seamfolk"]: height *= 1.09
	if row[16]>0: height *= 0.70 if row[16]==1 else 0.54
	scale = Vector2(height*[0.92,1.0,1.12][row[6]%3],height)
	position = Vector2(16,-2)
	rotation = 0
	if pose in [4,8,9]:
		rotation = -PI/2 if pose!=8 else -PI/3
		position = Vector2(16+16*height,-11)
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	last_frame = -1

func advance(t: float, pickup: float, cargo: Texture2D, tool: Texture2D) -> void:
	var frame := floori(t*24)
	if frame==last_frame and cargo==held and tool==implement:
		return
	last_frame = frame
	phase = t+float(row[0]%17)*0.137
	lift = smoothstep(0.0,0.42,t-pickup)
	held = cargo
	implement = tool
	queue_redraw()

func _dot(p: Vector2, r: float, color: Color) -> void:
	draw_circle(p,r,color,true,-1,true)

func _stroke(a: Vector2, b: Vector2, width: float, color: Color) -> void:
	draw_line(a,b,color,width,true)
	_dot(a,width*0.5,color)
	_dot(b,width*0.5,color)

func _panel(points: PackedVector2Array, color: Color) -> void:
	draw_colored_polygon(points,color)
	points.append(points[0])
	draw_polyline(points,INK,1.05,true)

func _leg(hip: Vector2, foot: Vector2) -> void:
	var knee := hip.lerp(foot,0.5)+Vector2(1,-0.6)
	_stroke(hip,knee,5.5,INK)
	_stroke(knee,foot,4.8,INK)
	_stroke(hip,knee,3.5,cloth.darkened(0.43))
	_stroke(knee,foot,3.0,HIDE)
	_stroke(foot,foot+Vector2(1.5,0),3.6,INK)
	_stroke(foot,foot+Vector2(1.5,0),1.6,HIDE.lightened(0.14))

func _arm(shoulder: Vector2, palm: Vector2, side: int) -> void:
	var joint := shoulder.lerp(palm,0.54)+Vector2(2.5*side,1.9)
	_stroke(shoulder,joint,5.6,INK)
	_stroke(joint,palm,4.4,INK)
	_stroke(shoulder,joint,3.9,cloth.lightened(0.08))
	_stroke(joint,palm,2.7,skin)
	_stroke(joint,joint.lerp(palm,0.26),3.7,LINEN)
	_dot(palm,2.3,INK)
	_dot(palm,1.5,skin.lightened(0.16))

func _head(h: Vector2, dir: int) -> void:
	var size_head := 8.0 if row[16]==0 else 9.1
	var back := facing==3
	var fringe := row[8]%5
	var top := h+Vector2(0,-3.0)
	if hairy and fringe in [1,3]:
		_stroke(top+Vector2(-5,-1),h+Vector2(-7-dir*3,8),7.3,INK)
		_stroke(top+Vector2(-5,-1),h+Vector2(-7-dir*3,8),5.3,hair)
	if hairy and fringe==2:
		_dot(top+Vector2(-3,-6),4.7,INK)
		_dot(top+Vector2(-3,-6),3.8,hair)
	for side in [-1,1]:
		var ear := h+Vector2(side*(size_head-0.4),0)
		if body in ["hollin","seamfolk"] or plan in ["amphibious","digitigrade_tail"]:
			_panel([ear+Vector2(0,2),ear+Vector2(side*5,-5),ear-Vector2(side*2,3)],skin)
		else:
			_dot(ear,2.4,INK)
			_dot(ear,1.5,skin)
	_dot(h,size_head+1.1,INK)
	_dot(h,size_head,skin.darkened(0.18))
	_dot(h+Vector2(-0.45,-0.75),size_head-0.55,skin)
	_dot(h+Vector2(-2.6,-2.5),size_head*0.55,skin.lightened(0.12))
	if not back:
		var face := h+Vector2(dir*3.6,1.6)
		if body!="murrow":
			for side in [-1,1]:
				if dir==side: continue
				var eye := face+Vector2(side*3.1+dir*1.6,0)
				if pose in [4,8,9] or fmod(phase,4.7)<0.13:
					_stroke(eye-Vector2(1,0),eye+Vector2(1,0),0.85,INK)
				else:
					_stroke(eye,eye+Vector2(0,1),2.0,INK)
					_dot(eye-Vector2(0.2,0.2),0.34,Color.WHITE)
				draw_line(eye+Vector2(-1.3,-2),eye+Vector2(1.1,-2.1),hair,0.85,true)
		if pose in [10,11] and sin(phase*13)>0:
			_dot(face+Vector2(0,3.6),1.0,INK)
		else:
			draw_arc(face+Vector2(0,2),1.7,0.9,2.16,8,INK,0.65,true)
	if hairy:
		if back:
			_dot(h,size_head,hair)
		else:
			_stroke(top+Vector2(-5,-1),top+Vector2(4,-2),7.1,INK)
			_stroke(top+Vector2(-5,-1),top+Vector2(4,-2),5.6,hair)
			_dot(top+Vector2(-5,-1.6),3.2,hair)
			_stroke(top+Vector2(-5,-1),h+Vector2(-6.5,fringe-2),3.9,hair)
			if fringe!=4:
				_stroke(top+Vector2(1,-3),top+Vector2(-2,0),3.6,hair)
			if fringe==1:
				_stroke(top+Vector2(4,-1),h+Vector2(6,3),3.3,hair)
		draw_arc(h,6.9,3.92,4.98,12,hair.lightened(0.26),1.15,true)
	else:
		for k in 3:
			_dot(top+Vector2(2.3*(k-1),-2+absf(k-1)),0.85,skin.darkened(0.4))
	if row[17]>0:
		_stroke(h+Vector2(-7,-2),h+Vector2(7,-3.5),2.5,LINEN)

func _draw() -> void:
	if row.size()<25: return
	var dir := -1 if facing==1 else (1 if facing==2 else 0)
	var front := -1 if dir==-1 else 1
	var moving := pose==1 or (pose==3 and (row[1]!=row[12] or row[2]!=row[13]))
	var stride := sin(phase*10.0) if moving else 0.0
	var beat := (1.0-cos(phase*8.0))*0.5
	var reach := (1.0-lift) if held else 0.0
	var working := pose==2 or (pose==5 and implement!=null)
	var crouch := maxf(reach,beat*0.7 if working else 0.0)
	var up := -absf(stride)*1.4+sin(phase*3.1)*0.45
	var hip := Vector2(0,-10+up+crouch*4+(5 if pose==5 else 0))
	var neck := hip+Vector2(front*crouch*4,-12+crouch*3)
	var head := neck+Vector2(front*crouch*2,-7.4)
	if pose==7: head.x-=front*3
	if plan in ["digitigrade_tail","serpentine","taur"]:
		var tail := hip+Vector2(-front*15,5+sin(phase*3))
		var wide := 5.5 if plan=="digitigrade_tail" else 11.0
		_stroke(hip,tail,wide+2,INK)
		_stroke(hip,tail,wide,skin.darkened(0.22))
		if plan=="taur":
			for side in [-1,1]:
				_leg(tail+Vector2(side*3,0),Vector2(tail.x+side*4,0))
		else:
			_stroke(tail,tail+Vector2(-front*5,-4),3,skin)
	if plan=="winged":
		for side in [-1,1]:
			for k in 4:
				var end := neck+Vector2(side*(16-k*2),k*4-4+beat*2)
				_stroke(neck,end,5,INK)
				_stroke(neck,end,3.6,skin.lightened(0.14*k))
	if plan!="serpentine":
		for side in [-1,1]:
			var foot := Vector2(side*3.1+side*stride*4,-maxf(side*stride,0)*3)
			_leg(hip+Vector2(side*2,0),foot)
	else:
		_stroke(hip,Vector2(-3,-3),8,skin)
	if row[16]==2:
		_stroke(hip,neck,15,INK)
		_stroke(hip,neck,13,LINEN)
		_stroke(hip+Vector2(-4,-4),neck+Vector2(5,2),4,cloth)
		_head(head,dir)
		return
	var hem := hip+Vector2(0,2+row[10]%4)
	_panel([neck+Vector2(-5,0),neck+Vector2(5,0),hem+Vector2(6,0),hem+Vector2(-6,0)],cloth.darkened(0.22))
	draw_colored_polygon([neck+Vector2(-4,0),neck+Vector2(2,0),hem+Vector2(1,-1),hem+Vector2(-5,-1)],cloth)
	_stroke(neck+Vector2(-4,0),hip+Vector2(4,-2),1.8,HIDE)
	_stroke(hip+Vector2(-5,-2),hip+Vector2(5,-2),2.3,HIDE.darkened(0.2))
	_dot(hip+Vector2(0,-2),1.3,BRASS)
	_stroke(neck+Vector2(-4,1),neck+Vector2(4,1),3.5,LINEN)
	if facing==3:
		_panel([neck+Vector2(-4,2),neck+Vector2(4,2),hip+Vector2(4,0),hip+Vector2(-4,0)],HIDE)
		draw_line(neck+Vector2(-4,6),neck+Vector2(4,6),BRASS,1,true)
	if plan=="four_armed":
		for side in [-1,1]:
			_arm(neck+Vector2(side*5,5),hip+Vector2(side*9,4),side)
	_head(head,dir)
	var prop := Vector2(front*8,-15+up)
	if working:
		prop = neck+Vector2(front*(10+beat*3),lerpf(-2,13,beat))
	if pose in [11,12]:
		prop = hip.lerp(head+Vector2(front*3,5),0.42+beat*0.58)
	if held:
		prop = prop.lerp(Vector2(front*9,-4),reach)
	hand = prop
	var icon := held if held else implement
	if icon and facing==3:
		draw_texture_rect(icon,Rect2(prop-Vector2(6,6),Vector2(12,12)),false)
	for side in [-1,1]:
		var palm := hip+Vector2(side*7+stride*side*3,-0.6)
		if held or (side==front and (working or pose in [6,11,12])):
			palm = prop+Vector2(side*3,2)
		elif pose==10 and side==front:
			palm = neck+Vector2(side*(10+beat*2),5-8*beat)
		_arm(neck+Vector2(side*5,3),palm,side)
	if icon and facing!=3:
		draw_set_transform(prop,front*(0.13 if held else (beat-0.5)*1.1))
		draw_texture_rect(icon,Rect2(-7,-7,14,14),false)
		draw_set_transform(Vector2.ZERO)
		_dot(prop+Vector2(front*3,3),1.7,skin)
	elif pose==11:
		_dot(prop,2.6,Color("bf573b"))
		_dot(prop-Vector2(0.8,0.9),0.8,BRASS)
	elif pose==12:
		_panel([prop+Vector2(-3,-2),prop+Vector2(3,-2),prop+Vector2(2,3),prop+Vector2(-2,3)],Color("79aebe"))
