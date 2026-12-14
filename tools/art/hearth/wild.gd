extends "brush.gd"
## Left-facing profile gait study. Each paw moves backwards at ground speed
## during stance, then lifts and recovers through the other half cycle.
const SHAPE := {
	# half length, half depth, belly clearance, stride, coat and muzzle
	"boar": [16,10,6,15,"784028","ad7045"],
	"bear": [25,15,11,34,"543020","ba8251"],
	"wolf": [17,7,12,29,"706d73","e3c99e"]
}
var kind: String
var run: float
var cycle: float
var reach: float
var depth: float
var belly: float
var length_px: float
var fur: Color
var muzzle: Color
var matte: bool

func setup(body: String):
	kind = body
	var b: Array = SHAPE[body]
	reach = b[0]
	depth = b[1]
	belly = b[2]
	length_px = b[3]
	fur = Color(b[4])
	muzzle = Color(b[5])

func show_pose(time: float, _winter: bool, mask: bool):
	matte = mask
	var order := ["boar","bear","wolf"].find(kind)
	var advance := clampf(time-0.35*order,0,10)
	var speed := [28.0,31.5,34.5][order] as float
	# Half-second ease into and out of the walk.
	var travel := advance
	if advance<0.5:
		travel = advance*advance
	elif advance>9.5:
		travel = 9.5-pow(10.0-advance,2.0)
	else:
		travel -= 0.25
	var distance := speed*travel
	run = smoothstep(0,0.5,advance)*(1-smoothstep(9.5,10,advance))
	cycle = TAU*distance/length_px
	position = Vector2(-35+order*126-distance,-132+order*4)
	queue_redraw()

func _draw():
	if not matte:
		shadow(Vector2.ZERO,reach+5,5)
	var sway := cos(cycle)*run
	var lift := -absf(sin(cycle))*run
	var back := Vector2(reach*0.62,-belly-depth+lift)
	var front := Vector2(-reach*0.67,back.y+sway*(2 if kind=="bear" else 0.6))
	for joint in [front,back]:
		_paw(joint,-1)
	match kind:
		"wolf":
			var tip := back+Vector2(24,10+sway*4)
			var points := PackedVector2Array()
			for i in 12:
				var u := i/11.0
				points.append(back.lerp(tip,u)+Vector2(0,sin(u*PI)*3.5))
			for i in range(11,0,-1):
				var w := 1.7+3.1*sin(PI*i/13)
				oval(points[i],w+1,w+0.6,INK)
			for i in range(11,0,-1):
				var w := 1.8+3.1*sin(PI*i/13)
				oval(points[i],w,w,fur if i<9 else muzzle)
				line(points[i],points[i]+Vector2(3,-w*0.67),1.18,fur.lightened(0.20))
		"boar":
			draw_arc(back+Vector2(7,-1),3,-2.5,2.5,12,INK,1.7)
		"bear":
			form(back+Vector2(9,-2),4,3,fur)
	var core := back.lerp(front,0.51)
	form(core,reach,depth,fur)
	form(front,reach*0.56,depth*1.13,fur,-0.24,0.2)
	patch(core,reach,depth,"fur")
	patch(front,reach*0.55,depth*1.1,"fur")
	for joint in [front,back]:
		_paw(joint,1)
	var skull := front+Vector2(-0.61*reach,depth*0.3)
	if kind=="wolf":
		skull.y -= 6
		limb(front,skull,12,fur)
		for s in [-1,1]:
			var ear := skull+Vector2(s*3,-3)
			panel([ear+Vector2(-3,0),ear+Vector2(1,-9),ear+Vector2(3,1)],fur)
			line(ear,ear+Vector2(0,-4),1.8,muzzle)
	if kind=="bear":
		skull.y -= sway*1.55
		for s in [-1,1]:
			form(skull+Vector2(s*6,-9),3.6,3.6,fur)
	if kind=="boar":
		skull.y += 1.8+absf(sway)
		panel([skull+Vector2(-3,-3),skull+Vector2(-7,-12),skull+Vector2(3,-5)],fur)
	var h := depth*0.75
	form(skull,h,h,fur)
	patch(skull,h,h,"fur")
	var snout := skull+Vector2(-h-1.3,3.0)
	form(snout,h*0.68,h*0.45,muzzle,-0.21,0.36)
	oval(snout-Vector2(h*0.53,0.7),2,2.1,INK)
	if kind=="boar":
		panel([snout+Vector2(0,2),snout+Vector2(-1,-4),snout+Vector2(3,1)],CREAM,0.5)
	oval(skull-Vector2(h*0.5,1.2),1.45,1.35,INK)
	oval(skull-Vector2(h*0.5+0.25,1.6),0.52,0.52,GOLD)
	# Irregular guard hairs anchored to the back, stable between frames.
	for i in 21:
		var u := i*0.05
		var p := front.lerp(back,u)+Vector2(-1,-depth*(0.79+0.23*sin(u*PI)))
		var tuft := Vector2(2.5,-1.0-(i*7%5)*0.36)
		if kind=="boar" and i<12: tuft.y -= 2.1
		line(p,p+tuft,1.3,fur.lightened(0.052*(i%4)))
		line(p+Vector2(0,3+i%3),p+Vector2(2,4+i%3),0.7,muzzle.darkened(0.2))

func _paw(joint: Vector2,side: int):
	var fore := joint.x<0
	var offset := (0.0 if fore else (0.16 if kind=="bear" else 0.49))
	var u := fposmod(cycle/TAU+offset+(0.5 if side<0 else 0),1.0)
	var swing := run*length_px*(u-0.25-smoothstep(0.5,1,u))
	var paw := Vector2(joint.x+swing+side*2,side*1.3+minf(0,sin(u*TAU))*length_px*0.14*run)
	var knee := joint.lerp(paw,0.68)+Vector2(2 if fore else -2,-1)
	var w := depth*0.49
	var c := fur if side==1 else fur.darkened(0.48)
	limb(knee,paw,w*0.68,c,0.66)
	limb(joint+Vector2(0,3),knee,w,c,0.43)
	form(joint+Vector2(0,3),w*0.84,w*0.93,c,0,0)
	patch(joint+Vector2(0,3),w*0.84,w*0.93,"fur")
	form(paw+Vector2(-1,0),w*0.68,1.55,c,0,0.55)
