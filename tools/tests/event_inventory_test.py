"""Regression tests for the Flight Recorder source inventory, not runtime captures."""
from pathlib import Path
import runpy
import tempfile
import unittest

G = runpy.run_path(str(Path(__file__).resolve().parents[1] / "docs/event_inventory.py"))
SOURCE = G["SOURCE"]
RustSource = G["RustSource"]


class EventInventoryTest(unittest.TestCase):
    def setUp(self):
        fixture = tempfile.TemporaryDirectory()
        self.addCleanup(fixture.cleanup)
        self.root = Path(fixture.name)
        self.write("realm/chronicle.rs", """
            fn severity(what: &RealmEventKind) -> Severity {
                if known(what) { Severity::Minor } else { Severity::Trace }
            }
            fn to_events(src: &[RealmEvent]) -> Vec<(u64, Severity, EventKind)> {
                src.iter().map(|e| (1, severity(&e.kind), EventKind::Realm)).collect()
            }
        """)
        self.write("events.rs", """
            pub enum EventKind { Raised { detail: (u32,u32) }, CaveIn, Realm, }
        """)
        self.write("raise.rs", """
            fn go(w: &mut World) {
                w.events.push(1, None, Severity::Minor, EventKind::Raised { detail: (1,2) });
            }
        """)
        self.write("realm/live.rs", """
            fn raise(w: &mut World, e: RealmEvent) {
                let sev = super::chronicle::severity(&e.kind);
                w.events.push(1, None, sev, EventKind::Realm);
            }
        """)

    def write(self, name, text):
        path = self.root / SOURCE / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def test_new_unraised_kind_requires_coverage_or_reservation(self):
        self.write("events.rs", "enum EventKind { Raised, CaveIn, Realm, Unraised }")
        with self.assertRaisesRegex(ValueError, "no production raise and not reserved: Unraised"):
            G["collect"](self.root)

    def test_reserved_kind_that_gains_a_raise_is_rejected(self):
        self.write("retired.rs", """
            fn revived(w: &mut World) {
                w.events /* actual call */ . push(1, None, Severity::Trace, EventKind::CaveIn);
            }
        """)
        with self.assertRaisesRegex(ValueError, "reserved kind is raised: CaveIn"):
            G["collect"](self.root)

    def test_explicit_receiver_is_also_a_live_raise(self):
        self.write("new_path.rs", """
            fn raise(sink: &mut EventSink) {
                crate::events::EventSink::push(sink, 1, None, Severity::Major, EventKind::CaveIn);
            }
        """)
        with self.assertRaisesRegex(ValueError, "reserved kind is raised: CaveIn"):
            G["collect"](self.root)

    def test_comments_strings_tests_and_readers_are_not_raises(self):
        self.write("viewer.rs", """
            // w.events.push(1, None, Severity::Trace, EventKind::CaveIn);
            /* outer /* inner */ w.events.push(1, None, Severity::Trace, EventKind::CaveIn); */
            fn line(k: EventKind) {
                let _ = r#"w.events.push(1, None, Severity::Trace, EventKind::CaveIn);"#;
                match k { EventKind::CaveIn => (), _ => (), }
            }
            #[cfg(test)]
            mod tests {
                fn sample(w: &mut World) {
                    w.events.push(1, None, Severity::Trace, EventKind::CaveIn);
                }
            }
        """)
        self.assertEqual(G["collect"](self.root)["CaveIn"], set())

    def test_direct_local_and_helper_severity(self):
        self.write("raise.rs", """
            fn rank() -> Severity { Severity::Trace }
            fn run(w: &mut World, condition: bool) {
                let event = EventKind::Raised { detail: (1,2) };
                let level = if condition { rank() } else { Severity::Trace };
                w.events.push(1, None, level, event);
                w.events.push(2, None, rank(), event);
                w.events.push(3, None, Severity::Minor, event);
            }
        """)
        sites = G["collect"](self.root)
        self.assertEqual(sorted(trace for _, trace in sites["Raised"]), [False, True])
        self.assertEqual(len(sites["Realm"]), 1)
        self.assertTrue(next(iter(sites["Realm"]))[1])

    def test_optional_and_collected_producers_and_realm_setup(self):
        self.write("raise.rs", """
            fn opt(w: &mut World) {
                let mut pending = None;
                if active() { pending = Some(EventKind::Raised); }
                if let Some(kind) = pending { w.events.push(1, None, Severity::Trace, kind); }
            }
            fn batch(w: &mut World) {
                let mut events = vec![];
                events.push((1, EventKind::Raised));
                for (when, kind) in events {
                    w.events.push(when, None, Severity::Minor, kind.clone());
                }
            }
        """)
        self.write("setup.rs", """
            fn fill(w: &mut World, input: &[RealmEvent]) {
                for (tick, sev, kind) in crate::realm::chronicle::to_events(input) {
                    w.events.push(tick, None, sev, kind);
                }
            }
        """)
        sites = G["collect"](self.root)
        self.assertEqual(sorted(trace for _, trace in sites["Raised"]), [False, True])
        self.assertEqual(sorted(path for path, _ in sites["Realm"]),
                         ["realm/live.rs", "setup.rs"])
        self.assertTrue(all(trace for _, trace in sites["Realm"]))

    def test_line_only_moves_and_same_file_repeats_keep_the_inventory_stable(self):
        original = G["render"](G["collect"](self.root))
        self.write("raise.rs", """
            // This shifts the raise down without changing its meaning.

            fn go(w: &mut World) {
                w.events.push(
                    1, None, Severity::Minor, EventKind::Raised { detail: (1,2) }
                );
                w.events.push(2, None, Severity::Minor, EventKind::Raised { detail: (1,2) });
            }
        """)
        self.assertEqual(G["render"](G["collect"](self.root)), original)
        self.assertIn("| `Raised` | `raise.rs` | no | raised |", original)

    def test_new_raise_file_and_trace_change_still_update_the_inventory(self):
        original = G["render"](G["collect"](self.root))
        self.write("elsewhere.rs", """
            fn other(w: &mut World) {
                w.events.push(1, None, Severity::Trace, EventKind::Raised { detail: (1,2) });
            }
        """)
        updated = G["render"](G["collect"](self.root))
        self.assertNotEqual(updated, original)
        self.assertIn("| `Raised` | `elsewhere.rs`, `raise.rs` | yes | raised |", updated)

    def test_unresolved_source_cannot_silently_become_covered(self):
        self.write("raise.rs", """
            fn go(w: &mut World, rank: Severity) {
                w.events.push(1, None, rank, EventKind::Raised);
            }
        """)
        with self.assertRaisesRegex(ValueError, "unresolved severity: rank"):
            G["collect"](self.root)


if __name__ == "__main__":
    unittest.main()
