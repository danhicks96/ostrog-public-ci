extends SceneTree
## Run with --fresh --seed=7 --steps=0 and a private XDG_DATA_HOME.

func _init() -> void:
	_run.call_deferred()

func _run() -> void:
	var problem := await _exercise()
	if problem != "":
		push_error(problem)
		quit(1)
		return
	print("COLONY_WATCH passed")
	quit()

# Use viewport hit testing for both pins and list buttons.
func _click(button: Control) -> void:
	await process_frame
	await process_frame
	await _at(button.get_global_rect().get_center())

func _at(point: Vector2) -> void:
	var motion := InputEventMouseMotion.new()
	motion.position = point
	root.push_input(motion, true)
	for down in [true, false]:
		var click := InputEventMouseButton.new()
		click.button_index = MOUSE_BUTTON_LEFT
		click.pressed = down
		click.position = point
		root.push_input(click, true)
		await process_frame

func _exercise() -> String:
	var app = preload("res://scenes/main.tscn").instantiate()
	root.add_child(app)
	app.set_process(false)
	app.sim.set_threaded(false)
	app._update_hud()
	var digest: String = app.sim.state_digest()
	var speed: int = app.speed_idx
	var watch = app.colony_watch
	if watch.visible: return "Map covered the opening view"
	await _click(app.watch_buttons.colonies)
	var camps: Array = app.sim.colony_watch(false)
	if not watch.visible or camps.is_empty() or camps.size() != watch.rows.size():
		return "Map failed to list the current communities"
	for row in camps:
		app.follow_id = 0
		app.cam.zoom = Vector2.ONE
		await _click(watch.pins[row.id])
		var expected: Vector2 = (Vector2(row.home.x,row.home.y)+Vector2.ONE*0.5)*app.TILE
		if app.cam.position != expected or app.view.view_z != row.home.z or app.follow_id != -1:
			return "Map pin did not take the camera to " + row.name
		if app.cam.zoom != Vector2(2,2) or not watch.visible:
			return "Zooming dismissed the tracker"
		app.cam.position = Vector2.ZERO
		await _at(watch.atlas.global_position + watch._point(Vector3(row.home)))
		if app.cam.position != expected: return "Home marker failed to focus " + row.name
		app.cam.position = Vector2.ZERO
		await _click(watch.rows[row.id].button)
		if app.cam.position != expected: return "List failed to focus " + row.name
	# A vanished marker cannot lead the camera to an old location.
	var at: Vector2 = app.cam.position
	app._visit_colony(2147483647)
	if app.cam.position != at: return "Stale camp moved the camera"
	await _click(watch.crossing)
	var start: Vector3i = app.sim.founding_site()
	if app.cam.position != (Vector2(start.x,start.y)+Vector2.ONE*0.5)*app.TILE or app.view.view_z != start.z:
		return "Could not return to the landing"
	app.view.known_only = true
	app.view.refresh()
	app._refresh_colonies()
	if not watch.discovery or watch.rows.size() != app.sim.colony_watch(true).size():
		return "A paused discovery change retained hidden camps"
	await _click(app.watch_buttons.hide)
	if watch.is_visible_in_tree(): return "World view retained a settlement overlay"
	app._set_world_only(false)
	await _click(watch.close_button)
	if app.panels.is_open(&"colonies"): return "Tracker did not close"
	var key := InputEventKey.new()
	key.keycode = KEY_Q
	key.pressed = true
	app._unhandled_input(key)
	if not watch.visible: return "Q failed to reopen the map"
	key.keycode = KEY_ESCAPE
	app._unhandled_input(key)
	if watch.visible: return "Esc failed to close the map"
	if app.speed_idx != speed or digest != app.sim.state_digest():
		return "Moving the camera altered the simulation"
	print("Checked ", camps.size(), " local camps")
	app.queue_free()
	for i in 10: await process_frame
	return ""
