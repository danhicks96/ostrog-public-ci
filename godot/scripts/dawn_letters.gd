extends RefCounted
## Dawn Letters (OST-861): at each dawn, yesterday's Catch Up card, if it holds news, waits at the
## screen edge until the viewer picks it up. This is the scheduler and the queue only: it draws
## nothing, opens nothing and never touches speed or focus. main.gd shows the letters.
##
## A day is a calendar day counted from the epoch (docs/TIME.md), numbered from 0; its dawn is
## 06:00. The card is taken when the dawn is seen and kept as it was, so a letter picked up days
## later still tells the day it was written about. Letters live only in memory: nothing is saved.

## 28 800 ticks a day and 1 200 an hour (docs/TIME.md).
const TICKS_PER_DAY := 28800
const DAWN_TICKS := 6 * 1200
const DAYS_PER_SEASON := 5
const SEASONS := ["Spring", "Summer", "Autumn", "Winter"]
## Letters kept waiting; a sixth pushes out the oldest.
const CAP := 5

## Waiting letters, oldest first: {day, from, to, text}. `day` is the day of the dawn.
var letters: Array = []
## Dawns passed over without their card being asked for or accepted although a previous day
## existed: the bridge can only render the day before the current one.
var unrendered := 0
var _armed := false
var _epoch := 0
var _tick := 0
var _dawn := -1

## The day of the last dawn at or before `tick`, or -1 before the first. Not the current day:
## before 06:00 today's dawn is still to come.
static func last_elapsed_dawn(epoch: int, tick: int) -> int:
	var since := tick - epoch
	if since < DAWN_TICKS:
		return -1
	return int((since - DAWN_TICKS) / TICKS_PER_DAY)

static func day_of(epoch: int, tick: int) -> int:
	return int(maxi(tick - epoch, 0) / TICKS_PER_DAY)

## The bounds `catch_up_span("previous_day")` reports on day `day` (view::summary::
## catch_up_span_bounds, rows after `from` up to and including `to`, `from` never below 0).
## Empty on day 0: there is no earlier day to tell of.
static func yesterday_window(epoch: int, day: int) -> Dictionary:
	if day < 1:
		return {}
	var start := epoch + day * TICKS_PER_DAY
	return {"from": maxi(start - TICKS_PER_DAY - 1, 0), "to": start - 1}

## The date a letter of dawn `day` tells of, in the HUD's calendar words. A date, not
## "Yesterday": the letter may be read long after.
static func title(day: int) -> String:
	var told := maxi(day - 1, 0)
	var year_days: int = DAYS_PER_SEASON * SEASONS.size()
	var of_year := told % year_days
	return "Year %d %s day %d" % [int(told / year_days) + 1,
		SEASONS[int(of_year / DAYS_PER_SEASON)], of_year % DAYS_PER_SEASON + 1]

## Start watching a world as it stands at `tick` (new, loaded or replaced): no letters, and dawns
## already passed are history, never told again.
func reset(epoch: int, tick: int) -> void:
	letters.clear()
	unrendered = 0
	_armed = true
	_epoch = epoch
	_tick = tick
	_dawn = last_elapsed_dawn(epoch, tick)

## Look at the world after stepping. `fetch` answers `catch_up_span("previous_day")` and is
## called at most once for each dawn, only for a dawn whose day is still the current one. A dawn
## is spent once seen, with or without news. True when a letter was added.
func observe(epoch: int, tick: int, fetch: Callable) -> bool:
	# Not started, another calendar, or time gone backwards: start over without telling.
	if not _armed or epoch != _epoch or tick < _tick:
		reset(epoch, tick)
		return false
	_tick = tick
	var dawn := last_elapsed_dawn(epoch, tick)
	if dawn <= _dawn:
		return false
	var crossed := dawn - _dawn
	# Day 0 has no yesterday.
	if _dawn < 0:
		crossed -= 1
	_dawn = dawn
	if dawn < 1:
		return false
	# Only the newest crossed dawn can still be rendered, and only on its own day: past
	# midnight "previous_day" already means a later window.
	if day_of(epoch, tick) != dawn:
		unrendered += crossed
		return false
	unrendered += crossed - 1
	var card: Dictionary = fetch.call()
	var window := yesterday_window(epoch, dawn)
	# Never keep another span's card under this day's name (the bridge answers for the tick it
	# stands at, which may have moved on, and answers nothing on an error).
	if not card.has("text") or int(card.get("from", -1)) != int(window["from"]) \
			or int(card.get("to", -1)) != int(window["to"]):
		unrendered += 1
		return false
	# Counts of routine work are not news (view::summary::CatchUpCard::has_news).
	if not bool(card.get("has_news", false)):
		return false
	letters.append({"day": dawn, "from": int(window["from"]), "to": int(window["to"]),
		"text": str(card["text"])})
	while letters.size() > CAP:
		letters.pop_front()
	return true

## Pick up the letter of dawn `day`: it leaves the queue. Empty if it is not waiting.
func take(day: int) -> Dictionary:
	for i in letters.size():
		if int(letters[i]["day"]) == day:
			var letter: Dictionary = letters[i]
			letters.remove_at(i)
			return letter
	return {}
