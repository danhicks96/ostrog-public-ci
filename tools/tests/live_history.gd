extends SceneTree
## Run in a fresh user directory. The real wizard, controller, bridge, history
## worker, autosave ring and first rendered region all participate.
const Screen := preload("res://scripts/history_reel.gd")

## These two transitions can occur between frames. Exercise their labels
## separately from the real requests below, including the local-only case.
class CompletedStage:
	var phase: String

	func poll_history(_with_terrain: bool) -> Dictionary:
		return {
			"phase": phase, "completed": 1, "total": 1, "ready": false, "realm_years": 0,
			"year": 0, "living": 0, "ruins": 0, "lines": PackedStringArray(),
		}

class Driver extends "res://scripts/main.gd":
	var entries := 0
	var rings := 0

	func _ready() -> void:
		# Headless startup ordinarily takes the unattended route.
		set_process(false)
		assets = preload("res://scripts/assets.gd").new()
		persist = preload("res://scripts/persist.gd").new()
		persist.load_settings()
		sim = SimHost.new()
		add_child(sim)
		_show_setup(251)

	func _prepare_new_autosaves() -> void:
		rings += 1
		super._prepare_new_autosaves()

	func _after_begin() -> void:
		entries += 1
		super._after_begin()

func _initialize() -> void:
	_run.call_deferred()

func _run() -> void:
	var problem := await _exercise()
	if problem != "":
		push_error(problem)
		quit(1)
		return
	print("LIVE_HISTORY passed")
	quit()

func _exercise() -> String:
	for phase in ["terrain", "traces"]:
		var stage := CompletedStage.new()
		stage.phase = phase
		var screen := Screen.new()
		root.add_child(screen)
		screen.watch(stage)
		screen.set_process(false)
		screen._read_progress()
		var expected := "Terrain complete." if phase == "terrain" else "Valley preparation complete."
		if screen.year_l.text != expected or screen.done or not screen.skip.disabled:
			return "A completed stage promised a later step or enabled arrival"
		screen.free()
	var app := Driver.new()
	root.add_child(app)
	var wizard = app.setup_panel
	wizard.realm_years = 50
	wizard.history_years = 50
	wizard.ancient_years = 250
	wizard.enhanced = true
	wizard.rerolls[3] = 8
	wizard.chosen = [1, 3, 6]
	var options: Dictionary = wizard.setup()
	var bad := options.duplicate(true)
	bad.premise = "not_an_opening"
	app._on_setup_chosen(bad)
	if app.starting_history != null or not wizard.visible or app.sim.tick() != 0 or app.rings != 0:
		return "An invalid request changed the active setup"
	wizard._begin()
	var panel = app.starting_history
	if panel == null or not panel.building or wizard.visible or not panel.skip.disabled:
		return "The wizard did not hand off to live construction"
	if app.sim.tick() != 0 or app.rings != 0 or app.entries != 0:
		return "The request attached a world before polling"
	if app.sim.start_history(options) == "" or app.sim.begin(options) == "":
		return "An overlapping setup request replaced the draft"
	panel._hurry_or_enter()
	if panel.done or app.entries != 0:
		return "A press bypassed construction"
	var elapsed := Time.get_ticks_msec()
	var seen := -1
	var stage := ""
	var rendered := 0
	while not panel.done:
		if Time.get_ticks_msec() - elapsed > 180000:
			return "Setup timeout"
		if is_instance_valid(app.view) or app.rings != 0 or app.sim.tick() != 0 or app.entries > 0:
			return "A preview published a playable world"
		if panel.shown_year < seen or panel.shown_year > 50:
			return "Progress reversed or ran ahead"
		if panel.shown_year != seen or panel.phase != stage:
			seen = panel.shown_year
			stage = panel.phase
			print("CUT ", stage, " year=", seen, " living=", panel.living, " ruins=", panel.ruins)
		if not panel.skip.disabled:
			return "Arrival enabled before commit"
		panel._hurry_or_enter()
		if panel.done:
			return "Input completed the worker"
		await process_frame
		rendered += 1
	if panel.skip.disabled or app.entries != 0 or app.rings != 1 or app.persist.ring_name.is_empty():
		return "Final commit did not gate arrival and a single autosave ring"
	if panel.shown_year != 50 or app.sim.realm_year() != 50 or app.sim.world_seed() != 251:
		return "Committed a different request"
	if not panel.map_rect.texture or panel.map_rect.texture.get_width() != int(app.sim.legends_map_size()) * panel.SCALE:
		return "Live map absent or wrong size"
	var digest: String = app.sim.state_digest()
	var reference := SimHost.new()
	root.add_child(reference)
	if reference.begin(options) != "" or digest != reference.state_digest():
		return "Polling or input changed the result"
	if not app.sim.poll_history(false).has("error"):
		return "Unexpected second publication"
	panel._hurry_or_enter()
	panel._hurry_or_enter()
	if app.entries != 1 or not is_instance_valid(app.view) or not is_instance_valid(app.cam):
		return "Arrival did not create precisely one working view"
	if app.sim.state_digest() != digest:
		return "First view mutated the world"
	app.sim.step(3)
	app.sim.sync()
	reference.step(3)
	reference.sync()
	if app.sim.state_digest() != reference.state_digest():
		return "First live ticks diverged"
	print("OPEN frames=", rendered, " digest=", digest, " played=", app.sim.tick())
	app.free()
	var zero := {"seed": 21, "history_years": 0, "realm_years": 0}
	var existing: String = reference.state_digest()
	if reference.start_history(bad) == "" or reference.state_digest() != existing:
		return "Invalid setup disturbed the installed world"
	if reference.start_history(zero) != "":
		return "Could not start a local-only setup"
	var local := Screen.new()
	root.add_child(local)
	local.watch(reference)
	local.set_process(false)
	if local.year_l.text != "Preparing the region" or not local.skip.disabled:
		return "The first frame promised a world map before a local-only setup"
	local.free()
	elapsed = Time.get_ticks_msec()
	while true:
		var cut: Dictionary = reference.poll_history(true)
		if cut.has("error") or Time.get_ticks_msec() - elapsed > 120000:
			return "Local-only setup did not finish"
		if not cut.is_empty() and (cut.has("terrain") or cut.phase in ["realm", "valley", "archives"]):
			return "The local-only setup invented a missing stage"
		if cut.get("ready", false):
			break
		if reference.state_digest() != existing:
			return "An unpublished draft displaced the last installed world"
		await process_frame
	if reference.world_seed() != 21 or reference.realm_year() != 0:
		return "The local-only result was not installed"
	reference.free()
	return ""
