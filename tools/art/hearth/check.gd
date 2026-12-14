extends SceneTree
## Verify kinematics separately from judging the screenshots.
const Study := preload("study.gd")
const Haul := preload("haul.gd")
var failures := 0

func check(ok: bool, message: String) -> void:
	if not ok:
		push_error(message)
		failures += 1

func _initialize():
	var heights := {}
	var trace: FileAccess
	if OS.get_environment("HEARTH_TRACE")!="":
		trace = FileAccess.open(OS.get_environment("HEARTH_TRACE"),FileAccess.WRITE)
		if trace==null:
			quit(1)
			return
	for c in Study.CAST:
		var rig := Haul.new(c[0],c[1],c[2],c[3],c[4],c[5])
		rig.sample(0)
		heights[rig.kind] = rig.ry-rig.head.y
		var before := rig.load_at+rig.at
		var max_gap := 0.0
		var max_move := 0.0
		var last_distance := 0.0
		var yaw := 0.0
		for frame in Study.LENGTH*Study.FPS:
			rig.sample(frame/float(Study.FPS))
			max_move = maxf(max_move,(rig.load_at+rig.at).distance_to(before))
			before = rig.load_at+rig.at
			check(rig.distance>=last_distance, "Route reversed")
			last_distance = rig.distance
			if rig.walk>0.99:
				check(rig.lift==1.0 and rig.grip==1.0,"Travel without the load")
				yaw = maxf(yaw,absf(rig.turn))
			if rig.kind=="below":
				if trace:
					var tip := rig.at+rig.spine(32)
					var hip := rig.at+rig.hip
					trace.store_line("%d,%f,%f,%f,%f"%[frame,tip.x,tip.y,hip.x,hip.y])
				for j in range(1,65):
					var gap := rig.spine(j*0.5).distance_to(rig.spine((j-1)*0.5))
					max_gap = maxf(max_gap,gap)
				if rig.walk>0.99:
					check(is_equal_approx(rig.hip.y,-rig.hip_height),"Biped bob on the tail")
		check(rig.at.distance_to(rig.goal)<0.01,"Missed rest spot")
		check(rig.seat==1 and rig.grip==0 and rig.lift==0,"No release or sit")
		check(yaw>0.95,"No turn")
		check(max_move<7.0,"Cargo jumped")
		check(max_gap<4.0,"Discontinuous tail")
		print(c[0]," ",c[1]," peak load displacement ",snappedf(max_move,0.01)," peak spine interval ",snappedf(max_gap,0.01))
	check(heights.holm>1.5*heights.human,"Holm too short")
	check(heights.grisk<0.7*heights.human,"Grisk too tall")
	check(Haul.BODIES.holm[7]>Haul.BODIES.human[7] and Haul.BODIES.human[7]>Haul.BODIES.grisk[7],"Collapsed stride lengths")
	print("Failures ",failures)
	quit(1 if failures else 0)
