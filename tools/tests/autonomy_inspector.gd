extends SceneTree
## Use --stage=demo --seed=7 --steps=0 and a disposable Godot user directory.
## This runs the actual controls, native host and save worker without a display.

const WorldView := preload("res://scripts/world_view.gd")

func _init() -> void:
	_run.call_deferred()

func _run() -> void:
	var problem := _exercise()
	if problem != "":
		push_error(problem)
		quit(1)
		return
	print("AUTONOMY_INSPECTOR passed")
	quit(0)

func _exercise() -> String:
	if not "--stage=demo" in OS.get_cmdline_user_args():
		return "The inspector fixture needs --stage=demo."
	var app = preload("res://scenes/main.tscn").instantiate()
	root.add_child(app)
	app.set_process(false)
	app.sim.set_threaded(false)
	var wizard = preload("res://scripts/setup.gd").new()
	root.add_child(wizard)
	wizard.start(app.sim, 7)
	wizard.goto(5)
	if wizard.setup()["enhanced"]:
		return "New worlds should default to baseline."
	for ctrl in wizard.body.get_children():
		if ctrl is CheckBox and ctrl.text.contains("Enhanced"):
			ctrl.button_pressed = true
	var options: Dictionary = wizard.setup()
	wizard.free()
	if not options["enhanced"]:
		return "The new game checkbox did not change the policy."
	options.realm_years = 0
	options.history_years = 0
	if app.sim.begin(options) != "":
		return "Could not begin the fixture world."
	app._world_replaced()
	var people: Array[int] = []
	var agents: PackedInt32Array = app.sim.agents()
	for i in range(0, agents.size(), WorldView.AGENT_STRIDE):
		if agents[i + 4] == 0:
			people.append(agents[i])
	if people.size() < 2:
		return "The arrival did not yield two visible people."
	app.selected_id = people[0]
	app._update_inspect()
	app._show_senses(true)
	app.sim.step(240)
	app.view.refresh()
	var layer := -1
	for offset in range(0, agents.size(), WorldView.AGENT_STRIDE):
		if agents[offset] == people[0]:
			layer = agents[offset + 3]
	var rays: Dictionary = app.sim.sense_lines(layer, people[0])
	if rays.rows.is_empty() or rays.labels.size() * 7 != rays.rows.size():
		return "No selected perception contacts or mismatched labels."
	for n in rays.labels.size():
		if rays.rows[7 * n] != people[0]:
			return "Selection leaked contacts from a neighbour."
	app._update_inspect()
	if not app.inspect_text.contains("Perception"):
		return "No perception summary."
	var traced: String = app.sim.state_digest()
	app._show_senses(false)
	if not app.sim.sense_lines(layer, -1).rows.is_empty() or app.sim.state_digest() != traced:
		return "Switching off left contacts behind or changed the world."
	var before: String = app.sim.state_digest()
	app.why_btn.pressed.emit()
	if not app.inspect_text.contains("Enhanced"):
		return "Why? did not identify the active policy."
	app.compare_btn.pressed.emit()
	app.selected_id = people[1]
	app._update_inspect()
	if not app.inspect_text.contains("Remembered places"):
		return "The memory pin did not survive changing the selection."
	app.moments_btn.pressed.emit()
	if not app.inspect_text.contains("Moments · through tick"):
		return "The arrival record did not appear."
	if before != app.sim.state_digest():
		return "Reading a record altered the simulation."
	var save := ProjectSettings.globalize_path("user://inspector_%d.hfsave" % OS.get_process_id())
	if app.sim.save_slot_exists(save) or not app.sim.save_to(save):
		return "Could not create the fixture save."
	for i in 3000:
		var status: String = app.sim.save_status()
		if status == "ok":
			break
		if status != "saving" and status != "":
			return "Saving failed with " + status
		OS.delay_msec(10)
	if app.sim.load_from(save) != "":
		return "The fixture save did not load."
	app._world_replaced()
	if app.moments_id >= 0 or app.pinned_id >= 0:
		return "The replaced world kept old inspector state."
	app.selected_id = people[0]
	app._update_inspect()
	if app.sim.state_digest() != before or not app.inspect_text.contains("Enhanced"):
		return "The save lost the selected policy or simulation state."
	return ""
