extends RefCounted
## The History panel's text and which colony year is opened in it (OST-142). A year's link
## opens its record in place (again to close it); "earlier" and "later" turn its pages. The
## filter links choose what to read that year for (OST-143). The native host supplies the lines.

const Rules := preload("res://scripts/rules.gd")

const EMPTY_YEAR := "Nothing notable is recorded for this year."
const EMPTY_GROUP := "Nothing notable is recorded in this group for this year."
const GROUPS := {"all": "All", "lives": "Lives", "troubles": "Troubles", "customs": "Customs",
	"building": "Building", "world": "World"}

## The colony year opened (as SimHost counts it, 0 is Year 1), or -1 for none, and its page.
var open_year := -1
var open_page := 0
var open_group := "all"
## The line of the last `text` on which the opened year starts, or -1.
var open_line := -1

func reset() -> void:
	open_year = -1
	open_page = 0
	open_group = "all"
	open_line = -1

## Takes a link of the History text: "year:Y" opens or closes year Y, "year:Y:P" shows its
## page P, and "year-group:Y:GROUP" restarts that year in the selected group. False otherwise.
func follow(meta: String) -> bool:
	var p := meta.split(":")
	if p.size() == 3 and p[0] == "year-group":
		if open_year < 0 or not p[1].is_valid_int() or p[1].to_int() != open_year or not GROUPS.has(p[2]):
			return false
		open_group = p[2]
		open_page = 0
		return true
	if p.size() < 2 or p.size() > 3 or p[0] != "year":
		return false
	for i in range(1, p.size()):
		if not p[i].is_valid_int() or p[i].to_int() < 0:
			return false
	var year := p[1].to_int()
	if year != open_year:
		open_group = "all"
	if p.size() == 3:
		open_year = year
		open_page = p[2].to_int()
	elif year == open_year:
		reset()
	else:
		open_year = year
		open_page = 0
	return true

## The whole panel from SimHost.history's answer; `sim` is asked for the opened year's page.
## The colony's own years first, newest first, then the record and its customs, then the
## past (#203: it opened on "501 years before the portal" and ~150 rows of the wider world).
func text(d: Dictionary, sim: Object) -> String:
	open_line = -1
	var s := "[b]History[/b]\n\n"
	if d["colony"].size() > 0:
		s += "[color=#9a9a9a]Select a year to open or close its record[/color]\n"
	for e in d["colony"]:
		var year := int(e[2])
		if year == open_year:
			open_line = s.count("\n")
		s += "[url=year:%d][b]%s[/b][/url]  %s\n" % [year, e[0], e[1] if e[1] != "" else "quiet"]
		if year == open_year:
			s += _year_text(sim.history_year_in(open_year, open_page, open_group))
	s += "\n[b]The record[/b]\n"
	for l in d["lines"]:
		s += l + "\n"
	if d["customs"].size() > 0:
		s += "\n[b]Why they do what they do[/b]\n"
		for c in d["customs"]:
			s += c + "\n"
	if d["territory"].size() > 0:
		s += "\n[b]%s before the portal[/b]\n" % Rules.sentence_start(sim.land_name())
		for e in d["territory"]:
			s += "[b]%s[/b]  %s\n" % [e[0], e[1]]
	if d["world"].size() > 0:
		s += "\n[b]The wider world[/b]  [color=#9a9a9a][L] Legends has every year[/color]\n"
		for e in d["world"]:
			s += "[b]%s[/b]  %s\n" % [e[0], e[1]]
			for n in e[2]:
				s += "    %s\n" % n
	s += "\n[color=#9a9a9a]H or Esc to close   [V] toggles the view to what the community has seen[/color]"
	return s

## The opened year's page, set in under its year line.
func _year_text(y: Dictionary) -> String:
	var groups := PackedStringArray()
	for group in GROUPS:
		if group == open_group:
			groups.append("[b]%s[/b]" % GROUPS[group])
		else:
			groups.append("[url=year-group:%d:%s]%s[/url]" % [open_year, group, GROUPS[group]])
	var s := "    [color=#9a9a9a]Show[/color]  %s\n" % "   ".join(groups)
	var close_link := "[url=year:%d]close year[/url]" % open_year
	if int(y.get("pages", 0)) <= 0:
		open_page = 0
		var empty := EMPTY_YEAR if open_group == "all" else EMPTY_GROUP
		return s + "    [color=#9a9a9a]%s[/color]\n    %s\n" % [empty, close_link]
	# The simulation answers a page past the last with the last: follow what it sent.
	open_page = int(y["page"])
	var pages := int(y["pages"])
	var total := int(y["total"])
	s += "    [color=#9a9a9a]%s record, oldest first: page %d of %d (%d %s)[/color]\n" % [y["label"], open_page + 1, pages, total, "entry" if total == 1 else "entries"]
	var links := PackedStringArray()
	if open_page > 0:
		links.append("[url=year:%d:%d]< earlier[/url]" % [open_year, open_page - 1])
	if open_page + 1 < pages:
		links.append("[url=year:%d:%d]later >[/url]" % [open_year, open_page + 1])
	links.append(close_link)
	s += "    %s\n" % "   ".join(links)
	for l in y["lines"]:
		s += "    %s\n" % l
	return s
