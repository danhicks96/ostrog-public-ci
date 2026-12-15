extends SceneTree
## Run with --stage=demo --seed=7 --steps=0 and a private XDG_DATA_HOME.
const Figure := preload("res://scripts/render/illustrated_person.gd")

func _init() -> void:
	_run.call_deferred()

func _run() -> void:
	var problem := await _exercise()
	if problem != "":
		push_error(problem)
		quit(1)
		return
	print("LIFEPATHS passed")
	quit()

func _exercise() -> String:
	var app = preload("res://scenes/main.tscn").instantiate()
	root.add_child(app)
	app.set_process(false)
	app.sim.set_threaded(false)
	var wizard = preload("res://scripts/setup.gd").new()
	root.add_child(wizard)
	wizard.start(app.sim,7)
	wizard.goto(1)
	await process_frame
	await process_frame
	var map = wizard.world_rect
	var n: int = map.side
	if n<2 or map.data.size()!=n*n*4:
		return "Missing terrain channels"
	for id in [0,n-1,n*n-n,n*n-1,wizard.region_v]:
		if map.locate(map.center_of(id))!=id:
			return "The atlas lost a corner or its pin"
	var old: int = wizard.region_v
	var point: Vector2 = map.center_of(old)
	map.magnify(point,5.0)
	if map.locate(point)!=old:
		return "Zoom moved the chosen site"
	map._pan(Vector2(-5000,-5000))
	if map.locate(map.size-Vector2.ONE)!=n*n-1:
		return "Pan moved past the edge"
	map.reset_view()
	var seen := [false,false]
	for id in n*n:
		if id==old: continue
		var valid: bool = map.data[id*4+3]==1
		if seen[int(valid)]: continue
		var before: int = wizard.region_v
		var e := InputEventMouseButton.new()
		e.position = map.center_of(id)
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = true
		map._gui_input(e)
		if wizard.region_v!=(id if valid else before):
			return "Map overlay disagrees with settlement validator"
		seen[int(valid)] = true
		if seen[0] and seen[1]: break
	if not seen[0] or not seen[1]: return "Missing an embark case"
	wizard.goto(5)
	var options: Dictionary = wizard.setup()
	if options.ancient_years != 5000: return "Missing earlier history default"
	if not options.lifepaths: return "Life paths missing in new world"
	for c in wizard.body.get_children():
		if c is CheckBox and c.text.contains("Life paths"): c.button_pressed = false
	if wizard.setup().ancient_years != 0: return "Earlier ages remained enabled"
	if wizard.setup().lifepaths: return "Life paths cannot be disabled"
	wizard.free()
	options.history_years = 0
	options.realm_years = 0
	if app.sim.begin(options)!="": return "Could not begin"
	app._world_replaced()
	if not app.sim.legends_page("archives:0").contains("Local collection"): return "No archive index"
	if not app.sim.legends_page("work:0").contains("successful trials"): return "No authored work"
	app.view.refresh()
	var a: PackedInt32Array = app.sim.agents()
	var matched := false
	for i in range(0,a.size(),app.view.AGENT_STRIDE):
		if a[i+4]==0 and app.sim.inspect(a[i]).has("vocation"):
			matched = true
			break
	if not matched: return "No visible person's trade state reached inspection"
	var digest: String = app.sim.state_digest()
	var layer = app.view.entities
	var fig := Figure.new()
	root.add_child(fig)
	var current := PackedInt32Array()
	current.resize(app.view.AGENT_STRIDE)
	var log: Texture2D = app.view.field_art.prop("log")
	if not log or log.get_width()!=128: return "Missing high-resolution log"
	var data: Dictionary = app.view.assets.swaps
	for plan in ["biped","winged","four_armed","digitigrade_tail","huge_biped","small_biped","serpentine","taur","amphibious"]:
		for pose in 13:
			current[15] = pose
			fig.dress(current,0,{"plan":plan},data)
			fig.advance(1,1,log,null)
			if fig.lift>0: return "Item already raised"
			fig.advance(1.6,1,log,null)
			if fig.lift<1: return "Item never lifted"
			fig.advance(2,1,null,null)
			if fig.held!=null: return "Item stuck in hand"
	# Reuse a node with a different person already carrying an item. A cut to
	# someone already loaded isn't a pickup event.
	current[0] = 8902
	current[15] = 3
	app.view.carried[current[0]] = 0
	layer._used["figure"] = 0
	layer._figure(current,0,Vector2.ZERO)
	if layer.loads[current[0]][2]>=0: return "Invented a pickup for a new id"
	layer.previous_loads[current[0]] = [-1,0,-100.0]
	layer._figure(current,0,Vector2.ZERO)
	if layer.loads[current[0]][2]!=app.view.anim_t: return "Missed an observed pickup"
	if digest!=app.sim.state_digest(): return "Rendering changed the world"
	fig.free()
	app.free()
	return ""
