extends Node2D
## World-pixel brush kit shared by the rehearsal rigs. No atlas or board inputs.
const INK := Color("251c24")
const TAN := Color("d39759")
const GOLD := Color("ffcc72")
const CREAM := Color("fff0cc")
const LEATHER := Color("70422e")
const WOOL := Color("f0d6a2")
const COAT := Color("36606a")

func oval(p: Vector2, w: float, h: float, c: Color, angle := 0.0) -> void:
	draw_set_transform(p, angle, Vector2(w,h))
	draw_circle(Vector2.ZERO,1.0,c)
	draw_set_transform(Vector2.ZERO)

func line(a: Vector2, b: Vector2, w: float, c: Color) -> void:
	draw_line(a,b,c,w)
	draw_circle(a,w*0.5,c)
	draw_circle(b,w*0.5,c)

func form(p: Vector2, w: float, h: float, c: Color, tilt := 0.0, edge := 0.8) -> void:
	if edge > 0:
		oval(p,w+edge,h+edge,INK,tilt)
	oval(p,w,h,c.darkened(0.36),tilt)
	oval(p-Vector2(w*0.06,h*0.14),w*0.93,h*0.83,c,tilt)
	oval(p-Vector2(w*0.22,h*0.43),w*0.56,h*0.38,c.lerp(CREAM,0.21),tilt)

func limb(a: Vector2,b: Vector2,w: float,c: Color,edge := 0.85) -> void:
	line(a,b,w+2*edge,INK)
	line(a,b,w,c.darkened(0.3))
	var lit := Vector2(-0.1,-0.16)*w
	line(a+lit,b+lit,w*0.60,c)
	line(a+lit*1.8,a.lerp(b,0.58)+lit*1.8,w*0.18,c.lerp(CREAM,0.19))

func panel(points: PackedVector2Array,c: Color,w := 0.85) -> void:
	draw_colored_polygon(points,c)
	if w>0:
		points = points.duplicate()
		points.append(points[0])
		draw_polyline(points,INK,w)

func timber(p: Vector2,angle: float) -> void:
	var tangent := Vector2.from_angle(angle)
	var normal := tangent.orthogonal()
	var a := p-tangent*14
	var b := p+tangent*14
	limb(a,b,7.0,Color("ac5728"))
	for i in [-2,0,2]:
		line(a+normal*i,b-tangent*4+normal*(i+0.3),0.63,Color("e8a356") if i>0 else Color("773b24"))
	paint_band(a,b,6.8,"bark")
	for k in [-8,7]:
		line(p+tangent*k-normal*3.3,p+tangent*(k+1)+normal*3.3,1.3,LEATHER)
	oval(b,2.6,3.65,INK,angle)
	oval(b,2.1,3.15,Color("ffda8c"),angle)
	oval(b,1.2,2.0,Color("b47138"),angle)
	oval(b,0.6,1.2,GOLD,angle)

func shadow(at: Vector2,w: float,h: float) -> void:
	for i in 5:
		oval(at,w*(1.2-0.15*i),h*(1.2-0.13*i),Color("27142429"))

const Swatch := preload("cloth.gd")
static var surface_detail := true

func wash(points: PackedVector2Array, uv: PackedVector2Array, kind: String) -> void:
	if not surface_detail: return
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	draw_polygon(points,PackedColorArray([Color.WHITE]),uv,Swatch.texture(kind))

func paint_band(a: Vector2,b: Vector2,w: float,kind: String) -> void:
	if a.distance_squared_to(b)<0.01: return
	var edge := a.direction_to(b).orthogonal()*w*0.5
	wash([a-edge,b-edge,b+edge,a+edge],[Vector2.ZERO,Vector2.RIGHT,Vector2.ONE,Vector2.DOWN],kind)

func patch(p: Vector2,w: float,h: float,kind: String) -> void:
	var pts := PackedVector2Array()
	var uv := PackedVector2Array()
	for j in 22:
		var d := Vector2.from_angle(j*TAU/22.0)
		pts.append(p+d*Vector2(w,h))
		uv.append(Vector2.ONE*0.5+d*0.5)
	wash(pts,uv,kind)
