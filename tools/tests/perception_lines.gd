extends SceneTree
## Exercise the real keyboard shortcuts and drawing methods with a live world.

func _init() -> void:
	_run.call_deferred()

func _key(app: Node, code: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.pressed = true
	app._unhandled_input(event)

func _run() -> void:
	var app = preload("res://scenes/main.tscn").instantiate()
	root.add_child(app)
	app.set_process(false)
	app.sim.set_threaded(false)
	_key(app, KEY_F10)
	if not app.view.sense_enabled or not app.sense_box.button_pressed:
		return _fail("F10 did not enable sensing.")
	app.sim.step(80)
	app.view.refresh()
	var digest: String = app.sim.state_digest()
	var data: Dictionary = app.sim.sense_lines(app.view.view_z, -1)
	if data.rows.is_empty() or data.rows.size() != 7 * data.labels.size():
		return _fail("Missing contacts.")
	var observers := {}
	for i in data.labels.size():
		observers[data.rows[i * 7]] = true
	if observers.size() < 2:
		return _fail("Missing colony overview.")
	await process_frame
	app.selected_id = data.rows[0]
	app._update_inspect()
	for kind in range(-1, 8):
		if app.view.sense_filter != kind:
			return _fail("Incorrect channel.")
		app.view.overlay.queue_redraw()
		await process_frame
		_key(app, KEY_F11)
	if app.view.sense_filter != -1:
		return _fail("Channel selection did not wrap.")
	_key(app, KEY_F10)
	if app.view.sense_enabled or app.sim.state_digest() != digest:
		return _fail("Display changed the simulation.")
	var summary: String = app.Rules.sense_summary([{"tick": 1, "options": [
		{"chosen": true, "score": 0.62, "sense_delta": 0.05, "sense_cue": "heard a cry nearby", "what": "check"},
		{"chosen": false, "score": 0.6, "sense_delta": 0.0, "what": "stay"}
	]}], true)
	if not summary.contains("ahead of stay"):
		return _fail("Missing ranking reversal.")
	print("PERCEPTION_LINES passed · %d observers · %d lines" % [observers.size(), data.labels.size()])
	app.free()
	quit(0)

func _fail(message: String) -> void:
	push_error(message)
	quit(1)
