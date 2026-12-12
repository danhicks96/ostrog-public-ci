extends SceneTree
## Compare the native bridge with the original colour loop on the same images.

func _initialize() -> void:
	var raw := PackedByteArray([
		115, 69, 44, 255, 115, 69, 44, 128, 115, 69, 44, 0, 255, 252, 248, 255,
		226, 180, 140, 255, 1, 2, 3, 255, 111, 32, 90, 255, 226, 180, 140, 0,
	])
	var image := Image.create_from_data(4, 2, false, Image.FORMAT_RGBA8, raw)
	var rgb := image.duplicate() as Image
	rgb.convert(Image.FORMAT_RGB8)
	image.generate_mipmaps()
	var from := ["#73452c", "#e2b48c", "#73452c", "#73452c00"]
	var to := ["#f0aa00", "#f0aa00", "#badcfe", "#ff76fb"]
	if not _same(image, from, to, "RGBA and mipmaps") or not _same(rgb, from, to, "converted RGB"):
		quit(1)
		return
	if not _same(rgb, [], [], "conversion with an empty palette"):
		quit(1)
		return
	if "--fixture-sheets" in OS.get_cmdline_user_args() and not _sheets():
		quit(1)
		return
	print("palette swap bytes match the reference")
	quit(0)

func _same(image: Image, from: Array, to: Array, label: String) -> bool:
	var expected := image.duplicate() as Image
	expected.convert(Image.FORMAT_RGBA8)
	var colors := {}
	var pairs := PackedInt64Array()
	for i in range(mini(from.size(), to.size())):
		var before := Color.html(from[i]).to_rgba32()
		var after := Color.html(to[i])
		colors[before] = after
		pairs.append(before)
		pairs.append(after.to_rgba32())
	for y in expected.get_height():
		for x in expected.get_width():
			var pixel := expected.get_pixel(x, y)
			if pixel.a != 0.0 and colors.has(pixel.to_rgba32()):
				expected.set_pixel(x, y, colors[pixel.to_rgba32()])
	var actual := image.duplicate() as Image
	PaletteSwap.recolor(actual, pairs)
	if actual.get_format() != expected.get_format() or actual.get_data() != expected.get_data():
		push_error("palette bytes differ on " + label)
		return false
	print("palette case %s: %d bytes" % [label, actual.get_data().size()])
	return true

func _sheets() -> bool:
	var assets := preload("res://scripts/assets.gd").new()
	for example in [
		["body_average_adult.png", "skin"],
		["body_grisk_average_adult.png", "skin"],
		["clothing_apron.png", "cloth"],
		["hair_01.png", "hair"],
	]:
		var path: String = example[0]
		var palette: Dictionary = assets.swaps[example[1]]
		var image := Image.new()
		if image.load_png_from_buffer(FileAccess.get_file_as_bytes("res://assets/people/" + path)) != OK:
			push_error("fixture sheet unavailable: " + path)
			return false
		var targets: Array = palette["targets"]
		for idx in [0, targets.size() / 2, targets.size() - 1]:
			if not _same(image, palette["source"], targets[idx], "%s variant %d" % [path, idx]):
				return false
	return true
