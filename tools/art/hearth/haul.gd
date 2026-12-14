extends RefCounted
## A distance-driven test of a single job. Measurements in world pixels.
## No social, personality, skill or job data belongs in these proportions.
const BODIES := {
	# height cm, standing hip & shoulder elevation, half-widths, head radii,
	# distance between footfalls, weight transfer, skin
	"human": [173,15,30,6.3,8.2,7.0,8.1,14,1.2,"c9865a"],
	"holm": [291,23,52,16,20,10.2,10.3,23,2.5,"767578"],
	"grisk": [111,8,17,4.6,5.3,6.1,5.8,8,0.72,"839763"],
	"tharn": [196,16,35,7,10,6.6,8,15,1.6,"b96740"],
	"below": [251,13,27,5.7,8,6.3,8.2,0,0,"b36b4a"]
}

var kind: String
var individual: int
var origin: Vector2
var goal: Vector2
var inward: float
var delay: float
var duration: float
var hip_height: float
var shoulder_height: float
var waist: float
var width: float
var rx: float
var ry: float
var step: float
var transfer: float
var skin: Color
var track := Curve2D.new()
var distance: float
var at: Vector2
var tangent: Vector2
var t: float
var walk: float
var turn: float
var seat: float
var bend: float
var grip: float
var lift: float
var hip: Vector2
var neck: Vector2
var head: Vector2
var load_at: Vector2
var angle: float
var phase: float
var arm_swing: float
var facing_away: float
var swivel: float

func _init(body: String, id: int, start: Vector2, end: Vector2, wait: float, seconds: float):
	kind = body
	individual = id
	origin = start
	goal = end
	delay = wait
	duration = seconds
	inward = signf(end.x-start.x)
	var b: Array = BODIES[body]
	hip_height = b[1]
	shoulder_height = b[2]
	waist = b[3]
	width = b[4]
	rx = b[5]
	ry = b[6]
	step = b[7]
	transfer = b[8]
	skin = Color(b[9])
	if id == 1:
		width *= 1.12
		waist *= 1.10
		rx += 0.7
		hip_height -= 1
		shoulder_height -= 1
		skin = Color("915136")
	track.bake_interval = 0.65
	track.add_point(start, Vector2.ZERO, Vector2(inward*4,62))
	track.add_point(end, Vector2(-inward*92, -5))

func sample(clock: float) -> void:
	t = clock - delay
	var travel := clampf((t-1.5)/duration,0,1)
	var stop := t-1.5-duration
	# Cruise at constant speed between short acceleration and braking ramps.
	const RAMP := 0.09
	var frac := travel-RAMP/2
	if travel < RAMP:
		frac = travel*travel/(2*RAMP)
	if travel > 1-RAMP:
		frac = 1-RAMP-(1-travel)*(1-travel)/(2*RAMP)
	distance = track.get_baked_length()*frac/(1-RAMP)
	at = track.sample_baked(distance)
	tangent = (track.sample_baked(distance+0.5)-track.sample_baked(distance-0.5)).normalized()
	walk = smoothstep(0.0,0.085,travel)*(1-smoothstep(0.91,1.0,travel))
	turn = lerpf(0.0,tangent.x,smoothstep(0.7,1.75,t))
	turn = lerpf(turn,inward*0.24,smoothstep(-0.65,0.15,stop))
	turn = lerpf(turn,inward*0.91,smoothstep(1.15,1.85,stop))
	seat = smoothstep(1.48,2.36,stop)
	var pickup := smoothstep(0.24,0.82,t)
	var down := smoothstep(0.15,0.83,stop)
	grip = pickup*(1-smoothstep(0.83,1.42,stop))
	lift = smoothstep(0.82,1.48,t)*(1-down)
	bend = (pickup*(1-smoothstep(0.82,1.57,t)) + down*(1-smoothstep(0.85,1.47,stop)))
	phase = distance*PI/maxf(1,step)
	facing_away = smoothstep(1.28,2.02,stop) if goal.y>100 else 0.0
	swivel = turn*(1.0-facing_away)
	var sway := cos(phase)*transfer*walk
	var up := -pow(sin(phase),2.0)*transfer*walk
	if kind=="below":
		sway = sin(distance*0.105)*walk*2.4
		up = 0.0
	arm_swing = sin(phase)*walk
	var drop := hip_height*(0.54*bend+0.61*seat)
	hip = Vector2(sway*0.4,-hip_height+up+drop)
	var breath := sin(clock*2.85+delay*7)*0.44
	neck = hip+Vector2(sway+inward*(bend*4+seat*1.2),-(shoulder_height-hip_height)*(1-0.39*bend-0.12*seat)+breath)
	head = neck+Vector2(swivel*2.7+inward*bend*1.5,-ry*0.84+1.9*bend)
	var resting := origin if stop<0 else goal
	var ground := resting-at+Vector2(inward*5,5)
	var carried := hip.lerp(neck,0.33)+Vector2(turn*(2.5 if kind=="tharn" else 5.5),0.7)
	load_at = ground.lerp(carried,lift)
	angle = inward*0.08 + lift*(-(0.22 if kind=="tharn" else 0.43)*turn+0.03*arm_swing)

func foot(side: int) -> Vector2:
	var lateral := side*waist*0.63
	var u := fposmod(phase/TAU+(0.5 if side<0 else 0.0),1.0)
	# The planted foot stays on a fixed sample of the path for half a cycle.
	var along := (0.5-2*u+2*smoothstep(0.5,1.0,u))*step
	var raised := maxf(0,-sin(u*TAU))*step*0.23
	var planted := track.sample_baked(distance+along)-at
	return Vector2(lateral*(1-absf(turn)*0.78), -side*turn*2.7)+walk*(planted-Vector2(0,raised))+seat*Vector2(inward*5+side*2,1)

func spine(i: float) -> Vector2:
	# A travelling wave follows the actual route through bends. The stationary
	# coil unwinds from the neck first, then gathers from the tip after arrival.
	var u := i/32.0
	var behind := 58.0*u
	var along := distance-behind
	var dir := (track.sample_baked(along+1)-track.sample_baked(along-1)).normalized()
	var wave := dir.orthogonal()*sin(along*0.145)*7.3*smoothstep(0.0,8.0,along)
	var path := track.sample_baked(along)-at+wave
	var coil := Vector2(-inward*(u*25+14*sin(u*TAU)),9*sin(u*TAU*1.25)-1.0)
	var extend := smoothstep(-25.0,5.0,along)
	var gather := smoothstep(0.0,1.55,t-1.50-duration+u*0.3)
	var p := (coil+origin-at).lerp(path,extend).lerp(coil,gather)
	return hip.lerp(p,smoothstep(0.0,0.22,u))
