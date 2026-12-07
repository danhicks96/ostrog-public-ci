extends SceneTree
## Run with Godot --headless --path godot --script tools/tests/crowd_camera_test.gd.

const CrowdCamera := preload("../perf/crowd_camera.gd")
const TEMP := "user://crowd-camera-gate-test.json"

func _initialize() -> void:
	var phases := [
		{"label": "upper", "z": 3, "from": [10, 10], "to": [10, 10]},
		{"label": "lower", "z": 2, "from": [20, 20], "to": [24, 24]},
	]
	var map := Vector3i(32, 32, 8)
	var levels := Vector2i(-4, 3)
	var camera := CrowdCamera.new()
	_write(phases)
	if not _expect(camera.read(TEMP, map, levels, 7).is_empty(), "valid cross-level route"):
		return
	if not _expect(camera.sample(2, 7)["tile"] == Vector2(10, 10), "stationary first block"):
		return
	if not _expect(camera.sample(3, 7)["z"] == 2, "transition at second block"):
		return
	if not _expect(camera.sample(5, 7)["tile"].is_equal_approx(Vector2(22.6666667, 22.6666667)), "pan with the remainder"):
		return
	if not _expect(camera.sample(6, 7)["tile"] == Vector2(24, 24), "pan reaches exact endpoint"):
		return
	if not _expect(not camera.read(TEMP, map, levels, 3).is_empty(), "reject undersampled route"):
		return
	phases[1]["z"] = 3
	_write(phases)
	if not _expect(not camera.read(TEMP, map, levels, 7).is_empty(), "reject single-level route"):
		return
	phases[1]["z"] = 2
	phases[1]["from"] = [20, 20.25]
	_write(phases)
	if not _expect(not camera.read(TEMP, map, levels, 7).is_empty(), "reject fractional tiles"):
		return
	phases[1]["from"] = [24, 24]
	_write(phases)
	if not _expect(not camera.read(TEMP, map, levels, 7).is_empty(), "reject a route with no pan"):
		return
	DirAccess.remove_absolute(ProjectSettings.globalize_path(TEMP))
	print("crowd camera path OK")
	quit(0)

func _write(phases: Array) -> void:
	var file := FileAccess.open(TEMP, FileAccess.WRITE)
	file.store_string(JSON.stringify(phases))
	file.close()

func _expect(pass_case: bool, label: String) -> bool:
	if not pass_case:
		push_error("crowd camera path: " + label)
		quit(1)
	return pass_case
