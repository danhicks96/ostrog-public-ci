extends SceneTree
## Run against the native host with a disposable user directory and --stage=demo.

func _init() -> void:
	_run.call_deferred()

func _run() -> void:
	var error := _exercise()
	if error != "":
		push_error(error)
		quit(1)
		return
	print("MISSING_SEVEN passed")
	quit(0)

func _exercise() -> String:
	var app = preload("res://scenes/main.tscn").instantiate()
	root.add_child(app)
	app.set_process(false)
	app.sim.set_threaded(false)
	# The full interface includes the running mission above the map.
	app._set_quiet(false)
	var wizard = preload("res://scripts/setup.gd").new()
	root.add_child(wizard)
	wizard.start(app.sim, 7)
	var opening = wizard.body.get_node_or_null("OpeningScenario")
	if opening == null or wizard.setup().premise != "missing_seven":
		return "The first scenario is missing."
	opening.item_selected.emit(1)
	wizard.goto(5)
	var classic: Dictionary = wizard.setup()
	if classic.premise != "classic":
		return "The choice was lost on the last page."
	for child in wizard.body.get_children():
		if child.is_queued_for_deletion():
			child.free()
	wizard.goto(0)
	opening = wizard.body.get_node("OpeningScenario")
	if opening.selected != 1:
		return "Back reset the choice."
	opening.item_selected.emit(0)
	var mission: Dictionary = wizard.setup()
	wizard.free()
	for options in [classic, mission]:
		options.realm_years = 0
		options.history_years = 0
		if app.sim.begin(options) != "":
			return "Failed to start " + options.premise
		app._world_replaced()
		app._update_hud()
		if options.premise == "classic":
			if app.sim.crossing_status() != "" or app.hud.text.contains("[M] Accounts"):
				return "Classic arrival acquired a search record."
			continue
		if not app.hud.text.contains("0 of 7"):
			return "An arrival disclosed an answer or lacked a mission."
		var before: String = app.sim.state_digest()
		var key := InputEventKey.new()
		key.keycode = KEY_M
		key.pressed = true
		app._unhandled_input(key)
		if not app.panels.is_open(&"legends") or app.legends_text.text.count("still seeking answers") != 3:
			return "The three accounts did not open. " + app.legends_text.text
		app._unhandled_input(key)
		if app.panels.is_open(&"legends") or app.sim.state_digest() != before:
			return "The record changed the simulation or failed to close."
		if app.sim.begin({"premise": "unknown"}) == "" or app.sim.state_digest() != before:
			return "Unknown opening replaced the current world."
	app.free()
	return ""
