extends SceneTree
## Run with --stage=demo --seed=7 --steps=0 and a private XDG_DATA_HOME.

func _init() -> void:
	_run.call_deferred()

func _run() -> void:
	var problem := await _exercise()
	if problem != "":
		push_error(problem)
		quit(1)
		return
	print("FIRST_WATCH passed")
	quit()

# Exercise hit testing, including children drawn on top of the scenario selector.
func _click(button: Control) -> void:
	await process_frame
	await process_frame
	var point := button.get_global_rect().get_center()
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
	await _click(app.more_toggle)
	if not app.bar_buttons["known"].is_visible_in_tree():
		return "More did not expose secondary controls"
	app._set_bar_visible(false)
	if app.more_panel.visible:
		return "Hidden bar left its controls on screen"
	app._set_bar_visible(true)
	var layer := CanvasLayer.new()
	layer.layer = 5
	root.add_child(layer)
	var wizard = preload("res://scripts/setup.gd").new()
	layer.add_child(wizard)
	wizard.start(app.sim, 7)
	var opening: OptionButton = wizard.body.get_node("OpeningScenario")
	await _click(opening)
	if not opening.get_popup().visible:
		return "The opening illustration blocked the scenario chooser"
	opening.get_popup().hide()
	await _click(wizard.quick)
	if wizard.page != 5 or wizard.next_button.disabled:
		return "Cannot review defaults"
	await _click(wizard.back_button)
	if wizard.page != 0:
		return "Back lost the starting page"
	await _click(wizard.steps_l.get_child(3))
	if wizard.page != 3:
		return "Traveller tab lost its destination"
	await _click(wizard.cards_root.get_child(3).get_child(0).get_child(-1).get_child(0))
	if wizard.swapping != 3 or not wizard.next_button.disabled:
		return "Ambiguous pending swap"
	await _click(wizard.cards_root.get_child(1).get_child(0).get_child(-1).get_child(0))
	if wizard.chosen != [0, 2, 3] or wizard.next_button.disabled:
		return "Swap lost the rest of the party"
	wizard._toggle(0)
	await _click(wizard.steps_l.get_child(5))
	if not wizard.next_button.disabled:
		return "Incomplete party could start"
	wizard.goto(3)
	wizard._toggle(0)
	wizard.goto(5)
	var options: Dictionary = wizard.setup()
	wizard.free()
	options.history_years = 0
	options.realm_years = 20
	options.ancient_years = 0
	if app.sim.begin(options) != "":
		return "Could not start the chosen crossing"
	app._world_replaced()
	app.view.refresh()
	var digest: String = app.sim.state_digest()
	var reel = preload("res://scripts/history_reel.gd").new()
	layer.add_child(reel)
	if not reel.start(app.sim):
		return "No history to review"
	var entered := [0]
	reel.finished.connect(func(): entered[0] += 1)
	await _click(reel.skip)
	if not reel.done or reel.timeline.value != reel.timeline.max_value or entered[0] != 0:
		return "Skip bypassed the final year"
	await _click(reel.skip)
	if entered[0] != 1:
		return "Arrival did not fire exactly once"
	reel.free()
	if app.view.light.sky_tex.get_size() != Vector2(app.view.w, app.view.h):
		return "Previous world left a lighting mask of the wrong size"
	app._frame_arrival()
	var site: Vector3i = app.sim.founding_site()
	if app.cam.position != Vector2(site.x + 0.5, site.y + 0.5) * app.TILE or app.view.view_z != site.z:
		return "Camera missed the landing"
	app._build_arrival(layer)
	app._refresh_arrival()
	if not app.arrival_panel.visible or app.arrival_people.size() != 3:
		return "Wrong number of arrival cards"
	for person in app.sim.people():
		if not app.arrival_people.has(person.id) or not app.arrival_people[person.id].text.text.contains(person.why):
			return "Card disagreed with the known party"
	var who: int = app.arrival_people.keys()[0]
	await _click(app.arrival_toggle)
	if app.arrival_cards.visible:
		return "Cards did not collapse"
	await _click(app.arrival_toggle)
	if not app.arrival_cards.visible or app.arrival_panel.get_global_rect().end.x > root.get_visible_rect().size.x:
		return "Cards reopened offscreen"
	app.view.known_only = true
	app._refresh_arrival()
	app._watch_arrival(who)
	if app.arrival_panel.visible or app.selected_id >= 0:
		return "Cards active over the knowledge lens"
	app.view.known_only = false
	app.view.sense_enabled = true
	app._refresh_arrival()
	if app.arrival_panel.visible:
		return "Cards obscured perception"
	app.view.sense_enabled = false
	app._refresh_arrival()
	app._toggle_accounts()
	app._refresh_arrival()
	if app.arrival_panel.visible or not app.panels.is_open(&"legends"):
		return "Missing Seven accounts unavailable"
	app._toggle_accounts()
	app._show_people()
	await _click(app.trade_toggle)
	if app.trade_page != 0 or app.people_list_box.get_child_count() != 4:
		return "Trades displayed undisclosed people"
	var trade: String = app.sim.inspect(who).vocation.get_slice("\n", 0)
	if not app.people_list_box.get_child(1).get_child(0).text.contains(trade):
		return "Missing trade in the directory"
	app._show_waiting()
	if app.panels.is_open(&"people") or not app.panels.is_open(&"waiting"):
		return "Waiting work overlapped the directory"
	app.panels.close(&"waiting")
	app._refresh_arrival()
	await _click(app.arrival_people[who].card.get_child(1).get_child(0))
	if app.follow_id != who or app.selected_id != who or not app.panels.is_open(&"inspect"):
		return "Follow did not open the chosen person's story"
	if digest != app.sim.state_digest():
		return "Viewing a person changed the simulation"
	app._show_trade_page(0)
	app._world_replaced()
	if app.panels.is_open(&"people") or app.trade_page >= 0:
		return "Loaded game retained old trades"
	if app.arrival_panel != null or not app.arrival_people.is_empty():
		return "Loaded game retained old arrival cards"
	layer.free()
	app.free()
	return ""
