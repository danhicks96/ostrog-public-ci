extends "brush.gd"
## Static dressing on the world camera. Separate RNG from simulation.
var rng := RandomNumberGenerator.new()
var winter := false

func _draw():
	rng.seed = 613
	var ground := Color("b98a51") if not winter else Color("a6afb0")
	for i in 12:
		oval(Vector2(0,5),480-i*10,280-i*7,Color(ground,0.082))
	for j in 320:
		var p := Vector2.from_angle(rng.randf()*TAU)*Vector2(418,230)*sqrt(rng.randf())
		oval(p,rng.randf_range(13,48),rng.randf_range(7,21),Color(ground.lightened(rng.randf()*0.28),0.19),rng.randf_range(-0.5,0.5))
	for j in 26:
		oval(Vector2(sin(j)*10,62+cos(j)*7),184-j*4,146-j*4,Color("a3623514"),0.21*sin(j*2))
	for j in 1100:
		var p := Vector2.from_angle(rng.randf()*TAU)*Vector2(456,241)*sqrt(rng.randf())
		var tone := Color("61372044") if j%3==0 else Color("ffeba950")
		oval(p,rng.randf_range(0.45,3.5),0.78,tone,rng.randf_range(-0.5,0.5))
		if j%7==0:
			oval(p+Vector2(3,1),2,1.25,Color("452e2757"))
	for j in 132:
		var a := rng.randf()*TAU
		var p := Vector2.from_angle(a)*Vector2(415,219)*rng.randf_range(0.86,1.06)
		for i in 8:
			var v := p+Vector2(rng.randf_range(-6,6),rng.randf_range(-2,2))
			line(v,v+Vector2(rng.randf_range(-3,3),rng.randf_range(-8,-3)),1.43,Color("776f31").lightened(i*0.052))
		if j%4==0:
			form(p,5,3.5,Color("887567"),0.3,0.5)
	for s in [-1,1]:
		var base := Vector2(s*355,117)
		for i in 4:
			timber(base+Vector2(i%2*6,-i*5),s*0.1)
		var trees := []
		for j in 10:
			var point := Vector2(s*(385+rng.randf_range(0,88)),rng.randf_range(-92,280))
			if point.x < -400 and point.y<10: continue
			trees.append(point)
		for j in 7:
			trees.append(Vector2(s*rng.randf_range(14,375),rng.randf_range(259,349)))
		trees.sort_custom(func(a,b):return a.y<b.y)
		for tree in trees:
			_tree(tree,rng.randf_range(0.53,1.12))

func _tree(p: Vector2,k: float):
	shadow(p,33*k,10*k)
	limb(p,p-Vector2(0,48*k),8*k,LEATHER)
	var leaf := [Color("935132"),Color("556034"),Color("975d24"),Color("465936")][rng.randi()%4] as Color
	for j in 28:
		var a := j*2.4
		var u := sqrt(1-j/28.0)
		var q := p+Vector2(cos(a)*u*30,sin(a)*u*25-58)*k
		var r := rng.randf_range(9,16)*k
		var c := leaf.lightened((1-u)*0.25).darkened(u*0.4)
		form(q,r,r*0.89,c,0,0.13)
		for i in 8:
			var tip := q+Vector2(rng.randf_range(-r,r),rng.randf_range(-r,0))
			oval(tip,k*2.6,k*1.4,c.lerp(CREAM,rng.randf_range(0.06,0.42)),a+i)
