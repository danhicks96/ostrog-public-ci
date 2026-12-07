extends SceneTree
## Real-client frame-time gate for WP-06 slice 6.1 (D53).
##
## Run from the godot directory on a real windowed GPU client:
##   ../tools/godot --path . --script ../tools/perf/frame_time.gd -- SAVE CSV FRAMES WARMUP CAMERA_JSON [SPEED]
##
## SAVE is a client-readable .hfsave directory containing the mixed-kind 500-person profile.
## CSV is written exactly as supplied (absolute paths are recommended).  Stage 1 has one sim
## worker and no renderer-preparation pool yet, so worker_busy_ms is deliberately zero and the
## verdict says so; later renderer stages must replace that column with their per-worker timers.

const FRAME_BUDGET_MS := 16.7
const FRAME_HARD_LIMIT_MS := 33.0
const TICKS_PER_SEC := 20.0
const TILE := 32.0
const WorldView := preload("res://scripts/world_view.gd")
const CameraPath := preload("crowd_camera.gd")

var startup_frames := 0
var measuring := false
var finished := false
var warmup := 30
var target_frames := 600
var measured := 0
var total_frames := 0
var previous_draw_us := 0
var refresh_accum := 0.0
var tick_accum := 0.0
var speed := 1
var camera: Camera2D
var route := CameraPath.new()
var setup_limits: Array[String] = []
var save_path := ""
var csv_path := ""
var sim
var view
var output: FileAccess
var wall_samples: Array[float] = []
var process_samples: Array[float] = []
var sim_samples: Array[float] = []
var render_wait_samples: Array[float] = []
var worker_samples: Array[float] = []

func _process(_delta: float) -> bool:
	if finished:
		return false
	if startup_frames == 0:
		startup_frames = 1
		_start()
		return false
	if not measuring:
		_measure_one_frame(_delta)
	return false

func _start() -> void:
	if DisplayServer.get_name().to_lower() == "headless":
		print("FRAME_TIME requires a windowed renderer; use frame_prep.gd for a headless measurement")
		quit(2)
		return
	var args := OS.get_cmdline_user_args()
	if args.size() < 2 or args.size() > 6:
		print("FRAME_TIME usage: SAVE CSV [FRAMES] [WARMUP] [CAMERA_JSON] [SPEED]")
		quit(2)
		return
	save_path = args[0]
	csv_path = args[1]
	if args.size() >= 3:
		target_frames = maxi(1, int(args[2]))
	if args.size() >= 4:
		warmup = maxi(0, int(args[3]))
	if args.size() >= 6:
		if not args[5].is_valid_int() or not int(args[5]) in [0, 1, 3, 10]:
			print("FRAME_TIME speed must be 0, 1, 3 or 10")
			quit(2)
			return
		speed = int(args[5])

	# The gate is intentionally a real-client measurement: no headless renderer and no vsync
	# pacing.  Keep the requested window stable so results from different machines compare.
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(Vector2i(1920, 1080))
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)

	sim = SimHost.new()
	get_root().add_child(sim)
	var err: String = sim.load_from(save_path)
	if err != "":
		print("FRAME_TIME load failed: %s" % err)
		quit(1)
		return
	sim.sync()
	if args.size() >= 5:
		err = route.read(args[4], sim.size(), sim.z_range(), target_frames)
		if err != "":
			print("FRAME_TIME camera path: %s" % err)
			quit(2)
			return
	else:
		route.fixed(sim.settlement_centre(), target_frames)
		setup_limits.append("no cross-level camera path")

	var assets = load("res://scripts/assets.gd").new()
	view = WorldView.new()
	get_root().add_child(view)
	view.setup(sim, assets)
	camera = Camera2D.new()
	get_root().add_child(camera)
	camera.make_current()
	_apply_camera(route.sample(0, target_frames))
	view.refresh()

	var adapter := RenderingServer.get_video_adapter_name()
	if adapter.is_empty():
		setup_limits.append("graphics adapter is unidentified")
	for name: String in ["llvmpipe", "softpipe", "swiftshader", "software rasterizer", "basic render driver"]:
		if name in adapter.to_lower():
			setup_limits.append("software renderer")
			break
	if DisplayServer.window_get_size() != Vector2i(1920, 1080) or DisplayServer.window_get_vsync_mode() != DisplayServer.VSYNC_DISABLED or Engine.max_fps != 0:
		setup_limits.append("window, VSync or frame cap did not match the gate")
	if speed == 0:
		setup_limits.append("simulation paused")
	_report_workload("start", true)
	output = FileAccess.open(csv_path, FileAccess.WRITE)
	if output == null:
		print("FRAME_TIME cannot open CSV: %s" % csv_path)
		quit(1)
		return
	output.store_line("frame,wall_ms,process_ms,render_wait_ms,sim_thread_ms,worker_busy_ms,worker_count,within_16_7,over_33,process_to_draw_ms,camera_phase,tile_x,tile_y,view_z")
	print("FRAME_TIME start save=%s frames=%d warmup=%d requested_window=1920x1080 actual_window=%s requested_vsync=off reported_vsync_mode=%d max_fps=%d renderer=%s adapter=%s" % [
		save_path, target_frames, warmup, str(DisplayServer.window_get_size()),
		DisplayServer.window_get_vsync_mode(), Engine.max_fps,
		ProjectSettings.get_setting("rendering/renderer/rendering_method", "unknown"),
		adapter])
	print("FRAME_TIME camera_phases=%d speed=%dx" % [route.phases.size(), speed])
	# The next process callback owns the first frame; setting this true here would leave the
	# harness rendering forever without ever entering _measure_one_frame.
	measuring = false

func _measure_one_frame(delta: float) -> void:
	measuring = true
	var frame_start := Time.get_ticks_usec()
	var shot: Dictionary = route.sample(maxi(0, total_frames - warmup), target_frames)
	var changed_height: bool = int(shot["z"]) != int(view.view_z)
	_apply_camera(shot)
	# Run the shipped client's simulation rate rather than a GPU-dependent one tick per frame.
	tick_accum += delta * TICKS_PER_SEC * speed
	var ticks := int(tick_accum)
	if ticks > 0:
		tick_accum -= ticks
		sim.step(mini(ticks, 400))
	sim.drain_feed()
	# Match the shipped client: bridge refreshes happen every 50 ms, while the scene's existing
	# render nodes still draw every frame.  Refreshing every frame would measure an artificial
	# worst case rather than the client loop in godot/scripts/main.gd.
	refresh_accum += delta
	if refresh_accum > 0.05 or changed_height:
		refresh_accum = 0.0
		view.refresh()
	var sim_ms: float = sim.last_step_ms()
	await RenderingServer.frame_post_draw
	var completed_draw_us := Time.get_ticks_usec()
	var preceding_draw_us := previous_draw_us
	previous_draw_us = completed_draw_us
	var wall_ms := (completed_draw_us - preceding_draw_us) / 1000.0
	var process_to_draw_ms := (completed_draw_us - frame_start) / 1000.0
	var process_s := float(Performance.get_monitor(Performance.TIME_PROCESS))
	var process_ms := process_s * 1000.0
	var render_wait_ms := maxf(0.0, process_to_draw_ms - process_ms)
	var worker_ms := 0.0  # Stage 1 has no render-preparation worker pool yet.
	# The interval includes frame pacing, scheduler delays and work before _process.
	# The first draw only establishes one end of the interval.
	if preceding_draw_us == 0:
		measuring = false
		return
	total_frames += 1
	if total_frames <= warmup:
		measuring = false
		return
	measured += 1
	wall_samples.append(wall_ms)
	process_samples.append(process_ms)
	sim_samples.append(sim_ms)
	render_wait_samples.append(render_wait_ms)
	worker_samples.append(worker_ms)
	var tile: Vector2 = shot["tile"]
	output.store_line(",".join(PackedStringArray([
		str(measured), _f(wall_ms), _f(process_ms), _f(render_wait_ms), _f(sim_ms), _f(worker_ms),
		"0", "1" if wall_ms <= FRAME_BUDGET_MS else "0", "1" if wall_ms > FRAME_HARD_LIMIT_MS else "0",
		_f(process_to_draw_ms), str(shot["label"]), _f(tile.x), _f(tile.y), str(shot["z"])])))
	measuring = false
	if measured >= target_frames:
		_finish()

func _finish() -> void:
	if finished:
		return
	finished = true
	measuring = false
	output.close()
	var p50 := _percentile(wall_samples, 0.50)
	var p95 := _percentile(wall_samples, 0.95)
	var p99 := _percentile(wall_samples, 0.99)
	var max_ms := _percentile(wall_samples, 1.0)
	var over16 := wall_samples.filter(func(v: float) -> bool: return v > FRAME_BUDGET_MS).size()
	var over33 := wall_samples.filter(func(v: float) -> bool: return v > FRAME_HARD_LIMIT_MS).size()
	var pass_gate := p95 <= FRAME_BUDGET_MS and over33 == 0
	sim.sync()
	_report_workload("end", false)
	print("FRAME_TIME CSV %s" % csv_path)
	if not setup_limits.is_empty():
		print("FRAME_TIME DIAGNOSTIC timing=%s p50=%.2f p95=%.2f p99=%.2f max=%.2f within_16_7=%d/%d over_33=%d reason=%s" % [
			"PASS" if pass_gate else "FAIL", p50, p95, p99, max_ms,
			wall_samples.size() - over16, wall_samples.size(), over33, "; ".join(setup_limits)])
		quit(2)
		return
	print("FRAME_TIME %s p50 %.2f p95 %.2f p99 %.2f max %.2f ms; within_16_7 %d/%d; over_33 %d; sim_thread_p95 %.2f ms; worker_count 0 (stage 1)" % [
		"PASS" if pass_gate else "FAIL", p50, p95, p99, max_ms, wall_samples.size() - over16,
		wall_samples.size(), over33, _percentile(sim_samples, 0.95)])
	quit(0 if pass_gate else 1)

func _apply_camera(shot: Dictionary) -> void:
	var tile: Vector2 = shot["tile"]
	camera.position = (tile + Vector2(0.5, 0.5)) * TILE
	view.view_z = shot["z"]
	var half := get_root().get_visible_rect().size / (2.0 * TILE)
	var top := tile + Vector2(0.5, 0.5) - half
	view.show_rect = Rect2i(floori(top.x) - 2, floori(top.y) - 3, ceili(2 * half.x) + 4, ceili(2 * half.y) + 6)

func _report_workload(when: String, initial: bool) -> void:
	var rows: PackedInt32Array = sim.agents()
	var kinds := {}
	var animals := 0
	var people: int = sim.population()
	for i in range(0, rows.size(), WorldView.AGENT_STRIDE):
		if rows[i + 4] == 0:
			kinds[rows[i + 22]] = true
		else:
			animals += 1
	print("FRAME_TIME workload=%s tick=%d people=%d kinds=%d animals=%d" % [
		when, sim.tick(), people, kinds.size(), animals])
	if initial and (people != 500 or kinds.size() < 2 or animals == 0):
		setup_limits.append("starting save is not the mixed 500-person crowd with animals")
	if not initial and people != 500:
		setup_limits.append("reader no longer sees 500 living people")
	if not initial or not route.seeks:
		return
	for phase in route.phases:
		for endpoint in ["from", "to"]:
			var tile: Vector2 = phase[endpoint]
			var half := get_root().get_visible_rect().size / (2.0 * TILE)
			var bounds := Rect2(tile + Vector2(0.5, 0.5) - half, 2.0 * half)
			var crowd := 0
			var wildlife := 0
			for i in range(0, rows.size(), WorldView.AGENT_STRIDE):
				var pos := Vector2(rows[i + 1], rows[i + 2]) + Vector2(0.5, 0.5)
				if rows[i + 3] == int(phase["z"]) and bounds.has_point(pos):
					if rows[i + 4] == 0:
						crowd += 1
					else:
						wildlife += 1
			print("FRAME_TIME view=%s %s z=%d people=%d animals=%d" % [
				phase["label"], endpoint, phase["z"], crowd, wildlife])
			if crowd < 2 or wildlife == 0:
				setup_limits.append("camera endpoint %s %s has no crowd or animals" % [phase["label"], endpoint])

func _percentile(values: Array[float], fraction: float) -> float:
	if values.is_empty():
		return 0.0
	var sorted: Array[float] = values.duplicate()
	sorted.sort()
	return sorted[mini(sorted.size() - 1, maxi(0, int(ceil(float(sorted.size()) * fraction)) - 1))]

func _f(value: float) -> String:
	return "%.3f" % value
