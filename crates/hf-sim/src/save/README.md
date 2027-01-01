# Save and load

[Root map](../../../../README.md#architecture-map) · [Chronicle](../chronicle/README.md) · [Bridge](../../../hf-godot/README.md)

[Save module](mod.rs) owns the compatibility boundary. A save package contains a manifest plus the world
snapshot and a separate chronicle. [Snapshot](snapshot.rs) defines durable world state; transient caches
are rebuilt rather than treated as saved history. [Migration](migrate.rs) documents the supported version
transition. Do not infer a format mismatch from a file's name alone.

<!-- BEGIN GENERATED: save-contract -->
<!-- Written by tools/docs/readme_tables.py; edit the code, then rerun it. -->

Current writer format: **2** (see [FORMAT_VERSION](mod.rs)).

<!-- END GENERATED: save-contract -->

A planned drink saves its selected source with the activity. Older format-2 saves only recorded
the stand. If that drink is still pending when loaded, the person makes a fresh choice instead
of taking water from a source the save did not name. The [drink-source guards](../../tests/drink_source.rs)
cover both cases.

An agent's [knowledge](../mind/README.md#where-a-tip-came-from) carries the
source of each retained report. On loading a save without source records,
the holder can still use those notes. A confidence value or an entry in the
recent advice list cannot establish who saw something. The
[learning guards](../../tests/autonomy_learning.rs) cover an older map and
a newly saved relay.

On desktop the bridge settles the sim, captures the snapshot and pins the chronicle; background work
commits the package. Time the capture separately from database backup and directory writes. The [client](../../../../godot/README.md)
chooses a valid autosave or explicit save to load. Test with a disposable copy; never run compatibility probes
against the sole copy of an active world. See the [save-memory guard](../../tests/save_memory.rs).

If an overwrite is interrupted, the client can load the last readable `.old` copy. It never uses an
uncommitted `.tmp` copy. If a hard stop leaves a stale `.ostrog-save-writing` marker, close any running
game or launcher first and remove only the marker from the save directory before resuming writes.

Loading reads only the three recorded files and writes nothing beside them. The chronicle is opened
as an immutable read-only file after its checksum passes, so a save loads from a read-only folder and
ignores any journal or shared-memory file left beside it. See the [read-only save guards](../../tests/save_read_only.rs).

[First watch](../../../../docs/FIRST-WATCH.md) adds optional ground deposits to the snapshot and
lineage and observation maps to Life paths. All three default to empty in older saves.
