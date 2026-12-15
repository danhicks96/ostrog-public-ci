extends VBoxContainer
## A single read-only profile, used for a candidate and for a known inhabitant.
const Portrait := preload("res://scripts/portrait.gd")
const GOLD := Color("ffda94")
const AQUA := Color("8ed9d0")
const PALE := Color("e7eff1")
const MUTED := Color("b3c8d2")
const TABS := ["Skills", "Personality", "Life & ties", "Health", "Knowledge"]
var record: Dictionary
var pages: HBoxContainer
var details: VBoxContainer
var scroll: ScrollContainer
var tab := 0
var picture: Control
var preview := false
var peers: Array

func _label(parent: Control, value: String, size := 16, color := PALE, wrap := false) -> Label:
	var label := Label.new()
	label.text = value
	label.add_theme_font_size_override("font_size",size)
	label.add_theme_color_override("font_color",color)
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	if wrap:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(label)
	return label

func _section(title: String) -> void:
	_label(details,title.to_upper(),14,AQUA)

func _lines(title: String, lines, empty := "") -> void:
	if lines.is_empty() and empty == "": return
	_section(title)
	if lines.is_empty():
		_label(details,empty,16,MUTED,true)
	for line in lines:
		_label(details,String(line),16,PALE,true)

func _value_row(parent: Control, title: String, v: float, formatted: String, color := AQUA) -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation",12)
	parent.add_child(row)
	_label(row,title,16).custom_minimum_size.x = 142
	var bar := ProgressBar.new()
	bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	bar.custom_minimum_size = Vector2(85,10)
	bar.show_percentage = false
	bar.max_value = 1.0
	bar.value = clampf(v,0,1)
	for style in ["background","fill"]:
		var bg := StyleBoxFlat.new()
		bg.bg_color = Color("32454e") if style=="background" else color
		bg.set_corner_radius_all(4)
		bar.add_theme_stylebox_override(style,bg)
	row.add_child(bar)
	var amount := _label(row,formatted,16,color)
	amount.custom_minimum_size.x = 56
	amount.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	return row

func display(data: Dictionary, row: Array, art: Dictionary, look: Dictionary, assets, initial := 0, group: Array = []) -> void:
	record = data
	preview = data.has("index")
	peers = group
	add_theme_constant_override("separation",12)
	var layout := HBoxContainer.new()
	layout.add_theme_constant_override("separation",26)
	layout.size_flags_vertical = Control.SIZE_EXPAND_FILL
	add_child(layout)
	var bio := VBoxContainer.new()
	bio.custom_minimum_size.x = 244
	bio.add_theme_constant_override("separation",8)
	layout.add_child(bio)
	picture = Portrait.new()
	picture.assets = assets
	picture.extent = Vector2(190,194)
	picture.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	picture.full = true
	bio.add_child(picture)
	picture.show_person(row,art,look)
	_label(bio,record.name,27,GOLD,true)
	_label(bio,"%s   ·   %d years" % [record.species,record.age],17,PALE,true)
	_label(bio,"%.0f cm    /    %.0f kg" % [record.height,record.mass],15,MUTED)
	if record.get("home","") != "":
		_label(bio,"From " + String(record.home),15,MUTED,true)
	bio.add_child(HSeparator.new())
	_label(bio,"FIRST IMPRESSIONS" if preview else "CURRENT TRAITS",13,AQUA)
	var traits: String = record.traits if preview else ", ".join(record.traits)
	_label(bio,traits if traits != "" else "No pronounced traits",16,PALE,true)
	if not preview:
		_label(bio,String(record.get("vocation","")).get_slice("\n",0),14,GOLD,true)
		_label(bio,String(record.get("activity","")),15,PALE,true)
		_label(bio,preload("res://scripts/rules.gd").mood_context(record),15,MUTED,true)
	else:
		_label(bio,"LEARNED BEFORE ARRIVAL",13,AQUA,true)
		_label(bio,"   ·   ".join(record.learned) if not record.learned.is_empty() else "No recorded skill bonuses",15,PALE,true)
	layout.add_child(VSeparator.new())
	var right := VBoxContainer.new()
	right.add_theme_constant_override("separation",14)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	layout.add_child(right)
	pages = HBoxContainer.new()
	right.add_child(pages)
	for i in TABS.size() - int(preview):
		var b := Button.new()
		b.toggle_mode = true
		b.text = TABS[i]
		b.custom_minimum_size.y = 38
		b.add_theme_font_size_override("font_size",16)
		b.add_theme_color_override("font_pressed_color",GOLD)
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		b.pressed.connect(select.bind(i))
		pages.add_child(b)
	scroll = ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	right.add_child(scroll)
	details = VBoxContainer.new()
	details.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	details.add_theme_constant_override("separation",10)
	var inset := MarginContainer.new()
	inset.add_theme_constant_override("margin_right",16)
	inset.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(inset)
	inset.add_child(details)
	select(initial)

func select(index: int) -> void:
	tab = clampi(index,0,pages.get_child_count()-1)
	for i in pages.get_child_count():
		pages.get_child(i).set_pressed_no_signal(i == tab)
	for node in details.get_children():
		details.remove_child(node)
		node.queue_free()
	scroll.scroll_vertical = 0
	match tab:
		0: _skills()
		1: _personality()
		2: _story()
		3: _health()
		4: _knowledge()

func _skills() -> void:
	_section("Practised ability   /   Level out of 20")
	var header := HBoxContainer.new()
	details.add_child(header)
	header.add_theme_constant_override("separation",12)
	_label(header,"Skill",14,MUTED).size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for title in ["Level","Aptitude","Skill XP","Work rate"]:
		var item := _label(header,title,14,MUTED)
		item.custom_minimum_size.x = 56 if title=="Level" else 86
		item.horizontal_alignment=HORIZONTAL_ALIGNMENT_RIGHT
	for key in record.training:
		var skill: Dictionary = record.training[key]
		var row := _value_row(details,key,skill.level/20.0,"%.1f" % skill.level)
		for n in 3:
			var value: String = ["%.2f×" % skill.aptitude,"%.1f" % skill.xp,"%.2f×" % skill.speed][n]
			var l := _label(row,value,16,GOLD if n==0 and skill.aptitude>1.0 else PALE)
			l.custom_minimum_size.x=86
			l.horizontal_alignment=HORIZONTAL_ALIGNMENT_RIGHT
	details.add_child(HSeparator.new())
	_label(details,"Aptitude affects how fast practice earns XP. Work rate shows the skill’s contribution before fatigue, tools or health affect the task.",15,MUTED,true)
	_lines("Learned by watching",record.get("observed",[]))
	if preview:
		_lines("From their earlier life",record.past)
	elif record.has("vocation"):
		_lines("Career and training",String(record.vocation).split("\n",false))

func _personality() -> void:
	_section("Temperament")
	for key in record.temperament:
		var v: float = record.temperament[key]
		_value_row(details,key,v,"%d%%" % roundi(v*100))
	_label(details,"These tendencies are a starting point. Pain, fatigue, stress and mood can change which traits come through.",15,MUTED,true)
	if not record.tendencies.is_empty():
		_lines("Personal traits",[", ".join(record.tendencies)])
	_lines("Beliefs brought from home" if preview else "Beliefs",record.get("beliefs",[]),"No recorded convictions.")
	if not preview:
		_lines("Intentions",record.get("intentions",[]))
		_lines("Ambitions",record.get("ambitions",[]))

func _story() -> void:
	if preview:
		_lines("Same household before the crossing",peers,"No one else in the ten shared this household.")
	else:
		var stories: Array = record.get("living_stories", [])
		if not stories.is_empty():
			_section("Living stories   ·   Last three days")
			for story in stories:
				_label(details, story.title, 18, GOLD)
				for beat in story.beats:
					var entry := HBoxContainer.new()
					entry.add_theme_constant_override("separation", 12)
					details.add_child(entry)
					var stamp := _label(entry, beat.when, 14, MUTED)
					stamp.custom_minimum_size.x = 132
					_label(entry, beat.line, 16, PALE, true)
			details.add_child(HSeparator.new())
		for key in ["partner","parents","children","community"]:
			if record.get(key,"") != "": _lines(key,[record[key]])
		_lines("Relationships",record.get("relationships",[]))
		if record.has("ancestry"):
			_lines("Family ancestry",["   ·   ".join(record.ancestry)])
			_label(details,"Family shares describe descent. %d of 14 inherited traits carry two different values." % record.paired,15,MUTED,true)
			if record.has("ears"):
				_label(details,"Ear shape   ·   %s   /   second copy   ·   %s" % [record.ears,record.carried_ears],16,AQUA,true)
	_lines("Before the portal",record.get("history",record.get("past",[])),"No life before the portal on record.")
	_lines("Memories",record.get("memories",[]))
	_lines("Customs",record.get("customs",[]))

func _health() -> void:
	if not preview:
		var body := String(record.get("body",""))
		_lines("Physical condition",["No recorded injuries or illness" if body=="sound" else body])
		for key in ["movement","hands","vision","hearing","blood","stress","pain"]:
			var v: float = record.get(key,0)
			_value_row(details,key.capitalize(),v,"%d%%" % roundi(v*100),Color("efac91") if key in ["pain","stress"] else AQUA)
	_section("Needs met at the crossing" if preview else "Needs met now")
	for key in record.condition:
		var v: float = record.condition[key]
		_value_row(details,key,v,"%d%%" % roundi(v*100),GOLD)
	if not preview:
		var mood := [record.get("feeling",""),record.get("mood_word","")].filter(func(s): return s != "")
		_lines("What they are feeling",mood)

func _knowledge() -> void:
	_lines("Techniques",record.get("techniques",[]),"No recorded techniques.")
	_lines("Remembered places",record.get("known_list",[]))
	_lines("Stories heard",record.get("tales",[]))
	_lines("Wearing",record.get("equipment",[]))
	_lines("Carrying",record.get("inventory",[]))
