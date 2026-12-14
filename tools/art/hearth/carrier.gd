extends "brush.gd"
## One renderer, a common load socket, anatomical anchors in haul.gd.
const Rig := preload("haul.gd")
var r: Rig
var winter := false
var matte := false
var hair: Color
var fabric: Color
var hood: bool

func show_pose(clock: float, bundled: bool, mask: bool) -> void:
	r.sample(clock)
	position = r.at
	winter = bundled
	matte = mask
	hair = Color("a53e21") if r.individual==0 else Color("36232a")
	hood = winter and r.individual!=0
	fabric = COAT if winter else WOOL
	queue_redraw()

func _draw() -> void:
	if not matte:
		shadow(Vector2.ZERO,r.width+3,4)
		if r.lift<0.95:
			shadow(r.load_at+Vector2(0,2),15,3)
	if r.kind == "below":
		_tail()
	else:
		for side in [-1,1]:
			_leg(side)
	var d := r.inward
	var hw := r.width*(1-0.18*absf(r.swivel) if r.kind!="tharn" else 1.0)
	var h := r.hip
	var n := r.neck
	if winter:
		# Roll and pack ride on the back. Keep the second shoulder girdle free.
		var p := n+Vector2(-d*(hw-0.5),4)
		form(p,5,7,LEATHER,0.15*d)
		limb(p-Vector2(3,6),p+Vector2(3,-6),5.8,Color("a54b32"))
		line(p+Vector2(1,-8),p+Vector2(1,-4),1.6,TAN)
		if r.kind!="tharn":
			var span := hw+3
			panel([n+Vector2(-hw,1),n+Vector2(hw,1),h+Vector2(span,4),h+Vector2(-span,4)],COAT.darkened(0.4))
	var hem := h+Vector2(0,2+r.seat)
	var hem_width := r.waist+1.2
	var shoulders := n+Vector2(0,1)
	var poly := PackedVector2Array([shoulders+Vector2(-hw,0),n+Vector2(0,-2),shoulders+Vector2(hw,0),
		hem+Vector2(hem_width,-1),hem+Vector2(0,1),hem+Vector2(-hem_width,-1)])
	panel(poly,fabric.darkened(0.28),1.65)
	draw_colored_polygon([poly[0],poly[1],poly[2]-Vector2(hw*0.34,0),poly[4],poly[5]],fabric)
	for i in [-1,0,1]:
		var fold := n+Vector2(hw*i*0.52,1)
		line(fold,h+Vector2(r.waist*i*0.47,0),1.2,Color("69282837"))
	if r.kind=="holm":
		form(h.lerp(n,0.33),r.waist+0.6,10.5,fabric,0,0.2)
		for i in range(-2,3):
			line(h+Vector2(i*5,-5),n+Vector2(i*5,6),1,Color("6135273a"))
	wash(poly,[Vector2.ZERO,Vector2(0.5,0),Vector2.RIGHT,Vector2.ONE,Vector2(0.5,1),Vector2.DOWN],"wool" if winter else "linen")
	# Bias folds toward the loaded shoulder. A small seam and leather clasp
	# give both outfits the same construction without colouring the peoples.
	var seam := n+Vector2(-hw*0.62,0)
	limb(seam,h+Vector2(r.waist*0.45,0),1.7,LEATHER,0.36)
	for j in 5:
		var stitch := seam.lerp(h+Vector2(r.waist*0.45,0),0.15*j+0.13)
		line(stitch,stitch+Vector2(0.33,0.19),0.41,GOLD)
	for j in 4:
		var p := h+Vector2(-r.waist*0.58+j*r.waist*0.33,-4.7)
		line(p,p+Vector2(1.2,0.9),0.6,Color("8f50286b"))
	limb(h+Vector2(-r.waist,-1),h+Vector2(r.waist,-1),2.3,LEATHER,0.55)
	form(h+Vector2(r.turn*3,-1),1.4,1.25,GOLD,0,0.35)
	if winter:
		limb(n+Vector2(-hw,1),n+Vector2(hw,1),5.6,Color("aa8867"))
		for j in 12:
			var a := j/11.0
			form(n+Vector2(lerpf(-hw,hw,a),sin(a*PI)*2),hw/7+0.65,2.3,WOOL,0,0)
	else:
		line(n-Vector2(3,0),n+Vector2(0,4),1.65,LEATHER)
		line(n+Vector2(3,0),n+Vector2(0,4),1.65,LEATHER)
	var palms := []
	for s in [-1,1]:
		palms.append(_arm(s,false))
		if r.kind=="tharn":
			palms.append(_arm(s,true))
	if r.facing_away>0.55 and winter:
		var pack := r.hip.lerp(n,0.55)
		form(pack,5.8,6.0,LEATHER)
		limb(pack-Vector2(5,4),pack+Vector2(5,-4),3.7,Color("ba6042"))
		oval(pack,1.2,1.1,GOLD)
	_head()
	timber(r.load_at,r.angle)
	for palm in palms:
		form(palm,1.5+r.width*0.08,1.3+r.width*0.08,r.skin,0,0.65)

func _leg(side: int) -> void:
	var a := r.hip+Vector2(side*r.waist*0.48,-1)
	var b := r.foot(side)
	var k := a.lerp(b,0.48)+Vector2(r.inward*(0.8+2*r.seat),-r.seat*3)
	var w := 1.65+r.waist*0.51
	limb(a,k,w,Color("664335"))
	limb(k,b,w*0.77,LEATHER)
	paint_band(a,k,w,"wool")
	paint_band(k,b,w*0.72,"bark")
	line(k-Vector2(w*0.4,0),k+Vector2(w*0.4,0),1.3,TAN)
	form(b+Vector2(r.turn*1.3,0),w*0.62,1.6+w*0.12,LEATHER,0,0.73)

func _tail() -> void:
	# Continuous, tapering skin beneath the scale plates. A turn can spread
	# their centres further apart than the thickness of the very last scale.
	var last := r.spine(32)
	for k in range(63,-1,-1):
		var j := k*0.5
		var p := r.spine(j)
		var w := 0.45+5.4*(1.0-j/33.0)
		line(last,p,w*2+0.75,INK)
		line(last,p,w*1.85,Color("40384b"))
		last = p
	for j in range(32,-1,-1):
		var p := r.spine(j)
		var w := 0.45+5.4*(1.0-j/33.0)
		if not matte:
			oval(p+Vector2(0,2),w+0.5,w,Color("221b2133"))
		oval(p,w+0.55,w+0.5,INK)
		oval(p-Vector2(0,w*0.16),w,w*0.84,Color("353049"))
		oval(p-Vector2(w*0.23,w*0.35),w*0.65,w*0.43,Color("565268"))
		if j%2==0:
			oval(p-Vector2(w*0.23,w*0.35),w*0.36,w*0.28,Color("292337"))
		if j%3==0:
			line(p-Vector2(w*0.3,w*0.7),p+Vector2(w*0.35,0),0.95,Color("ee8541"))

func _arm(s: int,lower: bool) -> Vector2:
	var four := r.kind=="tharn"
	var thick := 2.5+r.width*0.33
	var plane := 0.0 if four else r.swivel
	var a := r.neck+Vector2(s*(r.width-1)*(1-absf(plane)*0.24), (12 if lower else 2)-s*plane*2.5)
	var swing := r.arm_swing*s
	var rest := r.hip+Vector2(s*(r.waist+3)+2*swing,0)
	var socket := Vector2(s*6.0,2)
	if four:
		socket = Vector2(s*5,3.2) if lower else Vector2(s*12,-2.9)
		rest = r.hip+Vector2(s*10+2*swing,3) if lower else r.hip+Vector2(s*17-2*swing,-5)
	if four and not lower:
		rest = rest.lerp(r.hip+Vector2(s*9,-6),r.seat)
	var palm := rest.lerp(r.load_at+socket.rotated(r.angle),r.grip)
	var elbow := a.lerp(palm,0.51)+Vector2(s*thick*0.60-plane*3,2)
	if four:
		# Upper hands brace the ends. Lower forearms scoop up from below.
		elbow = Vector2(a.x+s*(6.0 if lower else 10.2),a.y+(10 if lower else 2)+r.bend*3+swing*0.8)
	limb(a,elbow,thick,fabric)
	form(a.lerp(elbow,0.2),thick*0.58,thick*0.56,fabric,0,0.26)
	for j in 3:
		var fold := a.lerp(elbow,0.48+0.13*j)
		line(fold-Vector2(1,0),fold+Vector2(0.9,s*0.6),0.58,Color("6e3b294a"))
	paint_band(a,elbow,thick*1.03,"wool" if winter else "linen")
	limb(elbow,palm,thick*0.64,LEATHER if winter else r.skin)
	if r.kind=="holm": paint_band(elbow,palm,thick*0.6,"stone")
	limb(elbow.lerp(palm,0.04),elbow.lerp(palm,0.20),thick*0.84,WOOL if winter else Color("ad7951"),0.35)
	return palm

func _head() -> void:
	var p := r.head
	var x := r.rx*1.08
	var y := r.ry*1.04
	var d := r.turn*(0.86+0.27*r.facing_away)
	var skin := r.skin
	var face := p+Vector2(d*x*0.485,1.0+r.bend*1.3-r.facing_away*2.0)
	if hood:
		form(p-Vector2(0,1),x+2.3,y+2.6,COAT)
		patch(p-Vector2(0,1),x+2.3,y+2.6,"wool")
		oval(p,x+1.3,y+1.1,INK)
	if r.facing_away>0.64:
		var crown := COAT if hood else skin
		form(p,x,y,crown)
		if hood:
			line(p-Vector2(2,y-1),p+Vector2(1,y-1),0.62,WOOL)
		else:
			oval(p+Vector2(0,2),x*0.84,y*0.70,crown.darkened(0.18))
			if r.kind=="below":
				for i in 4:
					line(p+Vector2(-4+i*2,-5),p+Vector2(-3+i*2,-3),1,Color("633343"))
		return
	# Different skulls. The heavy jaw continues into the neck on the Holm.
	match r.kind:
		"holm":
			var jaw := PackedVector2Array([p+Vector2(-x,-3),p+Vector2(-6,-y),p+Vector2(6,-y),p+Vector2(x,-3),
				p+Vector2(x,6),p+Vector2(5,y),p+Vector2(-7,y),p+Vector2(-x,5)])
			panel(jaw,skin.darkened(0.25),1.6)
			draw_colored_polygon([jaw[0],jaw[1],jaw[2],jaw[3],jaw[6]],skin)
			for i in 5:
				# A broken mineral plane at the temple.
				var q := p+Vector2(-x+2+i*2,-1-i*1.2)
				line(q,q+Vector2(1,-1),1.6,skin.lightened(0.2))
			panel([p+Vector2(-9,2),p+Vector2(-7,8),p+Vector2(-1,10),p+Vector2(-5,4)],skin.darkened(0.37),0)
			patch(p,x,y,"stone")
			line(face-Vector2(6,2),face+Vector2(4,-2),2.5,skin.lightened(0.22))
		"grisk":
			form(p-Vector2(0,1),x,y*0.91,skin)
			form(face+Vector2(-d,2),x*0.64,y*0.54,skin,0,0)
		"tharn":
			form(p,x,y,skin)
			form(p+Vector2(-d*0.5,-3),x*1.05,y*0.75,skin,0,0.49)
			oval(p+Vector2(-2,-5),x*0.39,y*0.28,skin.lightened(0.24))
		"below":
			form(p,x*0.93,y,skin,0.09*d)
			panel([p+Vector2(-5,1),p+Vector2(4,3),p+Vector2(2,y),p+Vector2(-4,5)],skin.darkened(0.10),0)
			for i in 4:
				line(p+Vector2(-4+i*2,-5),p+Vector2(-3+i*2,-3),1,Color("633343"))
		_:
			form(p,x,y,skin,0.04*d)
			if r.individual==1:
				form(p+Vector2(0,4),x*0.93,y*0.73,hair,0,0.35)
				oval(face+Vector2(0,0.4),x*0.64,y*0.44,skin)
	if not hood and r.kind!="holm":
		var ear := p+Vector2(-r.inward*x*0.94,1.2)
		form(ear,x*0.23,y*0.26,skin,0,0.44)
		oval(ear,0.78,1.1,skin.darkened(0.26))
	if not hood and r.kind=="human":
		if r.individual==0:
			form(p-Vector2(4,8.6),4.6,4.4,hair)
			for j in 4:
				draw_arc(p-Vector2(4,8.6),1.2+j*0.85,2.5+j,5.7+j,12,Color("ffb65b99"),0.54)
			line(p-Vector2(7,5),p-Vector2(2,7),1.3,GOLD)
			for j in 5:
				form(p+Vector2(-6.3+sin(j*1.7+r.arm_swing),j*3.4),2.3,2.6,hair,0,0.45)
		for j in 8:
			var angle := 3.04+j*0.44
			form(p+Vector2.from_angle(angle)*Vector2(x*0.76,y*0.69),2.7,2.25,hair,0,0.26)
	for s in [-1,1]:
		if s*d>0.92: continue
		var eye := face+Vector2(s*x*(0.4-0.09*s*d),0.24)
		oval(eye,1.63,1.70,skin.lightened(0.52))
		if fposmod(r.t+0.93*r.individual,3.79)<0.12 or r.bend>0.86:
			line(eye-Vector2(0.95,0),eye+Vector2(0.95,0),0.83,INK)
		else:
			var radius := 1.58 if r.kind=="grisk" else 1.23
			oval(eye,radius,radius*1.28,INK)
			oval(eye-Vector2(0.27,0.46),0.41,0.41,CREAM)
		var tilt := -0.15+0.36*r.bend
		line(eye+Vector2(-s,-2.0+tilt),eye+Vector2(s*1.2,-2-tilt),0.78,INK)
		if r.kind=="human":
			oval(eye+Vector2(0,1.9),1.6,0.83,Color("ee805666"))
	var mouth := face+Vector2(d*0.6,y*0.44)
	var smile := (0.31+0.55*r.seat)*(1.0-r.bend)
	for s in [-1,1]:
		line(mouth,mouth+Vector2(s*1.4,-smile),0.64,INK)
	oval(face+Vector2(0,1.5),0.92,0.56,skin.lightened(0.25))
