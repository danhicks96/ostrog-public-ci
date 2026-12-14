extends "brush.gd"

var clock := 0.0

func _draw():
	var o := Vector2.ZERO
	shadow(o,32,13)
	oval(o,25,14,Color("38222a"))
	oval(o,21,11,Color("863024"))
	for j in 16:
		var a := j*TAU/16.0
		form(Vector2(cos(a)*23,sin(a)*13),5.7,4.1,Color("867161").lightened((j*13%8)*0.03),sin(a)*0.3)
	for i in [-1,1]:
		timber(Vector2(0,-2),i*0.46)
	for layer in 13:
		var size := 1.0+0.1*sin(clock*6.2)
		oval(o-Vector2(0,8),size*(55-3.5*layer),size*(43-2.5*layer),Color("ff932c0b"))
	for i in 8:
		var phase := i*2+clock*6
		var p := Vector2((i-3.5)*3,-2+sin(i*1.4)*3)
		var h := 10+13*sin(PI*i/8.0)+sin(phase)*5
		var tip := p+Vector2(5*sin(phase*0.6),-h)
		var middle := p.lerp(tip,0.44)+Vector2(cos(phase)*2,0)
		panel([p+Vector2(-4,0),middle-Vector2(3,0),tip,middle+Vector2(4,0),p+Vector2(4,0)],Color("ff6c1b"),0)
		limb_flame(p,middle,tip)
	for i in 16:
		var u := fposmod(clock*(0.37+i*0.032)+i*0.756,1)
		var p := Vector2(5*cos(u*7+i)+u*(10+12*sin(i)),-10-u*55)
		oval(p,0.85,1.45,Color(1.0,0.7,0.26,1-u),-0.3)

func limb_flame(base: Vector2,mid: Vector2,tip: Vector2):
	line(base,mid,4.7,Color("ffb12e"))
	panel([mid-Vector2(2,0),mid.lerp(tip,0.6),mid+Vector2(2,0)],GOLD,0)
	line(base,base.lerp(mid,0.53),3.1,Color("fff1a0"))
