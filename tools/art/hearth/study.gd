extends SceneTree
## Standalone staged camera study. The sim supplies the terrain only.
const Haul := preload("haul.gd")
const Brush := preload("brush.gd")
const Carrier := preload("carrier.gd")
const FPS := 24
const LENGTH := 12
const CAST := [
	["holm",2,Vector2(-260,-65),Vector2(-42,0),0.09,5.92],
	["human",1,Vector2(276,-62),Vector2(41,0),0.82,5.22],
	["human",0,Vector2(-347,5),Vector2(-96,67),0.46,5.76],
	["tharn",3,Vector2(343,5),Vector2(96,67),0.04,5.64],
	["below",4,Vector2(-265,89),Vector2(-49,139),1.1,5.36],
	["grisk",5,Vector2(249,89),Vector2(46,139),0.42,5.04]
]
var actors := []
var clearing := preload("clearing.gd").new()
var hearth := preload("fire.gd").new()
var field
var stage := Node2D.new()
var cam := Camera2D.new()
var flags := OS.get_cmdline_user_args()
var mask := false
var bundled := false
var clock := 0.0
var play := false
var frozen := false
var cached := false

func _initialize():
	run.call_deferred()

func run():
	Brush.surface_detail = "flat" not in flags
	var sim := SimHost.new()
	root.add_child(sim)
	sim.set_threaded(false)
	var error := sim.opening(4127,[0,1,2],PackedInt64Array(),"steady")
	if error!="":
		push_error(error)
		quit(1)
		return
	field = preload("res://scripts/world_view.gd").new()
	root.add_child(field)
	field.setup(sim,preload("res://scripts/assets.gd").new())
	var site := sim.founding_site()
	var center := Vector2(site.x+1,site.y+5)*32+Vector2(16,16)
	root.add_child(cam)
	cam.position = center
	cam.zoom = Vector2.ONE * (2 if "close" in flags else 1)
	cam.make_current()
	field.view_z = site.z
	field.show_rect = Rect2i(Vector2i(center/32)-Vector2i(26,16),Vector2i(52,32))
	field.refresh()
	field.animation_frozen = true
	field.name_tags.hide()
	field.agents.clear()
	field.items.clear()
	field.structures.clear()
	field.thin.clear()
	field.bands.clear()
	field.sky = 0
	var remaining := PackedInt32Array()
	for i in range(0,field.plants.size(),6):
		var p := Vector2(field.plants[i],field.plants[i+1])*32+Vector2(16,32)-center
		if absf(p.x)>390 or p.y< -189 or p.y>246:
			remaining.append_array(field.plants.slice(i,i+6))
	field.plants = remaining
	field._rebuild_entities(true)
	# A staged hearth light in the game's usual grade pass.
	field.structures = PackedInt32Array([1,site.x+1,site.y+7,site.z,6,0,1,0])
	field.light.rebuild_lights()
	stage.position = center
	stage.z_index = 4
	root.add_child(stage)
	stage.y_sort_enabled = true
	clearing.position = center
	clearing.z_index = 3
	root.add_child(clearing)
	hearth.position = Vector2(0,64)
	stage.add_child(hearth)
	for body in ["boar","bear","wolf"]:
		var wild := preload("wild.gd").new()
		wild.setup(body)
		actors.append(wild)
		stage.add_child(wild)
	for c in CAST:
		var actor := Carrier.new()
		actor.r = Haul.new(c[0],c[1],c[2],c[3],c[4],c[5])
		actors.append(actor)
		stage.add_child(actor)
	mask = "mask" in flags
	bundled = "winter" in flags
	display(0)
	for n in 5:
		await RenderingServer.frame_post_draw
	var dest := OS.get_environment("HEARTH_OUT")
	if dest=="":
		play = true
		return
	# Cache only the static ground and trees when recording a locked camera.
	# The figures, fire and the client's light shader still run every frame.
	if not mask:
		stage.hide()
		field.light.hide()
		await RenderingServer.frame_post_draw
		var plate := Sprite2D.new()
		plate.texture = ImageTexture.create_from_image(root.get_texture().get_image())
		plate.scale = root.get_visible_rect().size / plate.texture.get_size() / cam.zoom
		plate.position = center
		root.add_child(plate)
		field.set_process(false)
		stage.show()
		cached = true
	var raw: FileAccess
	if "raw" in flags:
		raw = FileAccess.open(dest.path_join("frames.rgb"),FileAccess.WRITE)
		if not raw:
			quit(1)
			return
	var frames := range(LENGTH*FPS)
	if "sample" in flags:
		frames = [0,20,66,112,161,194,250]
	if "compare" in flags:
		frames = [150,150]
		Brush.surface_detail = false
	for i in frames:
		display(float(i)/FPS)
		await RenderingServer.frame_post_draw
		var im := root.get_texture().get_image()
		if raw:
			im.convert(Image.FORMAT_RGB8)
			raw.store_buffer(im.get_data())
			continue
		var path := dest.path_join("%04d.png"%i)
		if "compare" in flags:
			path = dest.path_join("paint.png" if Brush.surface_detail else "flat.png")
			Brush.surface_detail = true
		if im.save_png(path)!=OK:
			quit(1)
			return
	quit()

func display(time: float):
	field.visible = not mask and not cached
	field.light.visible = not mask
	clearing.visible = not mask and not cached
	if clearing.winter != bundled:
		clearing.winter = bundled
		clearing.queue_redraw()
	hearth.visible = not mask
	hearth.clock = time
	hearth.queue_redraw()
	field.hour = 19.18 if bundled else 15.5
	field.anim_t = time
	field.light.update(0.0)
	field.anim_ground.queue_redraw()
	RenderingServer.set_default_clear_color(Color("f8ecd6"))
	stage.modulate = Color.BLACK if mask else Color.WHITE
	for a in actors:
		a.show_pose(time,bundled,mask)

func _process(delta: float) -> bool:
	if play:
		if Input.is_action_just_pressed("ui_cancel"):
			quit()
		if Input.is_action_just_pressed("ui_accept"):
			frozen = not frozen
		if Input.is_action_just_pressed("ui_left"):
			mask = not mask
		if Input.is_action_just_pressed("ui_right"):
			bundled = not bundled
		if Input.is_action_just_pressed("ui_down"):
			Brush.surface_detail = not Brush.surface_detail
		if Input.is_action_just_pressed("ui_up"):
			cam.zoom = Vector2.ONE*(1 if cam.zoom.x>1 else 2)
		if not frozen:
			clock = fmod(clock+delta,LENGTH)
		display(clock)
	return false
