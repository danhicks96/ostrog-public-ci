extends PanelContainer
## A camera aid, with one marker per community in the current region.
## Stable IDs keep two camps with the same name or location independently selectable.

signal chosen(id: int)
signal dismissed

const SWATCH := ["f5cc86", "7de1dc", "f19a90", "c6b8ff", "bfde86", "9bc5ff"]
var atlas: TextureRect
var list: VBoxContainer
var scroll: ScrollContainer
var title: Label
var crossing: Button
var close_button: Button
var empty: Label
var rows := {}
var pins := {}
var selected := -1
var discovery := false
var extent := Vector2.ONE
var window := Rect2()
var next_read := 0
var next_image := 0
var snapshot := -1

func _ready() -> void:
	name = "ColonyWatch"
	set_anchors_preset(Control.PRESET_TOP_RIGHT)
	offset_right = -14
	offset_left = -298
	offset_top = 14
	grow_horizontal = Control.GROW_DIRECTION_BEGIN
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 8)
	add_child(column)
	var bar := HBoxContainer.new()
	column.add_child(bar)
	title = Label.new()
	title.add_theme_color_override("font_color",Color("d0e6e4"))
	title.add_theme_font_size_override("font_size",16)
	title.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.add_child(title)
	close_button = _button("Close", "Close colonies  [Esc]")
	close_button.pressed.connect(func(): dismissed.emit())
	bar.add_child(close_button)
	atlas = TextureRect.new()
	atlas.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	atlas.custom_minimum_size.y = 248
	atlas.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	atlas.clip_contents = true
	atlas.draw.connect(_draw_region)
	atlas.gui_input.connect(_on_map_input)
	atlas.resized.connect(_place_pins)
	column.add_child(atlas)
	scroll = ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	column.add_child(scroll)
	list = VBoxContainer.new()
	list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(list)
	empty = Label.new()
	empty.text = "No visible settlements"
	empty.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	list.add_child(empty)
	crossing = _button("Return to landing", "Look at the original arrival point")
	crossing.pressed.connect(func(): chosen.emit(-1))
	column.add_child(crossing)
	hide()

func _button(label: String, tip: String) -> Button:
	var b := Button.new()
	b.text = label
	b.tooltip_text = tip
	b.focus_mode = Control.FOCUS_NONE
	b.add_theme_font_size_override("font_size",14)
	b.custom_minimum_size.y = 30
	return b

func _choose(id: int) -> void:
	chosen.emit(id)

func _color(id: int) -> Color:
	return Color(SWATCH[id % SWATCH.size()])

func refresh(sim: SimHost, known: bool, bounds: Vector2, frame: Rect2, force := false) -> void:
	var now := Time.get_ticks_msec()
	if frame != window:
		window = frame
		atlas.queue_redraw()
	if force or discovery != known:
		snapshot = -1
		next_image = 0
		next_read = 0
	if now < next_read or snapshot == sim.tick(): return
	next_read = now + 500
	snapshot = sim.tick()
	extent = bounds
	discovery = known
	if now >= next_image:
		var data := sim.colony_relief(known)
		atlas.texture = null
		if data.size() == 128*128*3:
			atlas.texture = ImageTexture.create_from_image(Image.create_from_data(128,128,false,Image.FORMAT_RGB8,data))
		next_image = now + 4000
	_update_rows(sim.colony_watch(known), sim.land_name())

func _update_rows(current: Array, land: String) -> void:
	var latest := {}
	for row in current:
		latest[row.id] = row
	for id in rows:
		if not latest.has(id):
			pins[id].hide()
			pins[id].queue_free()
			pins.erase(id)
			rows[id].button.hide()
			rows[id].button.queue_free()
			if selected == id: selected = -1
	for id in latest:
		var row: Dictionary = latest[id]
		if rows.has(id):
			row.button = rows[id].button
		else:
			var pin := _button(str(id + 1), row.name)
			pin.custom_minimum_size = Vector2(30,30)
			var bg := StyleBoxFlat.new()
			bg.bg_color = Color("152832")
			bg.set_corner_radius_all(15)
			bg.set_border_width_all(2)
			bg.border_color = _color(id)
			pin.add_theme_stylebox_override("normal",bg)
			var hover: StyleBoxFlat = bg.duplicate()
			hover.bg_color = Color("40616a")
			pin.add_theme_stylebox_override("hover",hover)
			pin.add_theme_color_override("font_color",_color(id))
			pin.pressed.connect(_choose.bind(id))
			atlas.add_child(pin)
			pins[id] = pin
			var button := _button("", "")
			button.alignment = HORIZONTAL_ALIGNMENT_LEFT
			button.clip_text = true
			button.custom_minimum_size.y = 50
			button.add_theme_color_override("font_color",_color(id))
			button.pressed.connect(_choose.bind(id))
			list.add_child(button)
			row.button = button
		var b: Button = row.button
		var count := "%d visible" % row.people.size() if discovery else "%d local" % row.people.size()
		if row.away: count += "    %d away" % row.away
		var activity := "    ·    ".join(row.activity.slice(0,2))
		if activity.is_empty(): activity = "Away from " + land
		b.text = "%s   %s    ·    %s\n%s" % [id + 1, row.name, count, activity]
		b.tooltip_text = "%s  ·  %s\n%s\nZoom to this camp" % [row.name, row.home, "   ·   ".join(row.activity)]
		pins[id].tooltip_text = b.tooltip_text
	rows = latest
	title.text = "Colonies   %d" % rows.size() + ("   ·   Known" if discovery else "")
	empty.visible = rows.is_empty()
	var height := clampi(rows.size()*54,32,216)
	if height != int(scroll.custom_minimum_size.y):
		scroll.custom_minimum_size.y = height
		size.y = 0
	_place_pins()
	atlas.queue_redraw()

func _point(p: Vector3) -> Vector2:
	return (Vector2(p.x,p.y) + Vector2.ONE*0.5) / extent * atlas.size

func _on_map_input(event: InputEvent) -> void:
	if not event is InputEventMouseButton or event.button_index != MOUSE_BUTTON_LEFT or not event.pressed:
		return
	var nearest := -1
	var distance := 15.0
	for id in rows:
		var d := _point(Vector3(rows[id].home)).distance_to(event.position)
		if d < distance:
			distance = d
			nearest = id
	if nearest >= 0:
		atlas.accept_event()
		chosen.emit(nearest)

func _place_pins() -> void:
	for id in pins:
		var b: Button = pins[id]
		b.reset_size()
		var place := _point(Vector3(rows[id].home))
		var offset := Vector2(0,-32 if place.y >= 48 else 32)
		b.position = (place + offset - b.size/2).clamp(Vector2.ZERO,(atlas.size-b.size).max(Vector2.ZERO))

func _draw_region() -> void:
	for id in rows:
		var color := _color(id)
		var home := _point(Vector3(rows[id].home))
		atlas.draw_line(home,pins[id].get_rect().get_center(),color,1.7,true)
		atlas.draw_circle(home,6,Color("10232a"))
		atlas.draw_circle(home,5,color,false,1.6,true)
		for p in rows[id].people:
			atlas.draw_circle(_point(p),2.7,Color("14282b"))
			atlas.draw_circle(_point(p),1.7,color)
		if id == selected:
			atlas.draw_circle(home,12,color,false,1.8,true)
	var scale_xy := atlas.size / extent
	var box := Rect2(window.position * scale_xy, window.size * scale_xy)
	atlas.draw_rect(box,Color("fff6de"),false,1.6)
