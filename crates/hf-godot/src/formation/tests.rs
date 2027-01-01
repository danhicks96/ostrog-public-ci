use super::*;
use hf_sim::digest::digest;
use std::sync::mpsc::sync_channel;
use std::time::Duration;

fn request() -> Request {
    let mut setup = WorldSetup::new(251);
    setup.realm_years = 20;
    setup.history_years = 10;
    Request {
        setup,
        policy: DecisionPolicy::enhanced(),
    }
}

#[test]
fn a_stalled_year_waits_then_records_the_same_exact_events_as_unwatched_setup() {
    let (shown, waiting) = sync_channel(1);
    let (release, resume) = sync_channel(1);
    let job = Job::spawn(move |latest| {
        let mut frame = Frame::default();
        let ready = request().build(&mut |cut| {
            frame.visit(cut);
            *latest.lock().unwrap() = Some(frame.clone());
            if frame.phase == "realm" && frame.year == 1 {
                shown.send(()).unwrap();
                resume.recv_timeout(Duration::from_secs(60)).unwrap();
            }
        })?;
        Ok((ready, frame))
    })
    .unwrap();
    waiting.recv_timeout(Duration::from_secs(120)).unwrap();
    assert!(!job.is_ready());
    let first = job.take_frame().unwrap();
    assert_eq!(
        (first.phase, first.year, first.completed, first.total),
        ("realm", 1, 1, 20)
    );
    assert_eq!(first.terrain.len(), 3 * (first.side as usize).pow(2));
    assert!(first.living > 0);
    assert_eq!(first.marks.len(), (first.living + first.ruins) as usize * 2);
    assert!(first.feed.len() <= FEED);
    for _ in 0..1000 {
        assert!(job.take_frame().is_none());
        assert!(!job.is_ready());
    }
    release.send(()).unwrap();
    let ((mut full, end), (unseen, final_frame)) = (
        job.finish().unwrap(),
        Job::start(request()).unwrap().finish().unwrap(),
    );
    assert_eq!(end.phase, "opening");
    assert_eq!(end.year, 20);
    assert_eq!(end.marks, final_frame.marks);
    assert_eq!(end.feed, final_frame.feed);
    assert!(end.feed.len() <= FEED);
    assert_eq!(first.year, 1);
    assert_eq!(digest(&full.session.world), digest(&unseen.session.world));
    assert_eq!(full.early, unseen.early);
    assert!(!full.early.is_empty());
    for result in [&full, &unseen] {
        // Trace events stay in the pending stream for the first tick, but the
        // chronicle intentionally keeps them out of real_history.
        assert_eq!(result.session.world.events.pending, result.early);
        let mut query = result
            .session
            .chronicle
            .conn
            .prepare(
                "SELECT event_id,tick,severity,kind,x,y,z,detail FROM real_history ORDER BY id",
            )
            .unwrap();
        let mut records = query.query([]).unwrap();
        for e in &result.early {
            assert!(!result.session.unwritten(e));
            if e.severity == Severity::Trace {
                assert!(result.session.chronicle.history_id(e.id).unwrap().is_none());
                continue;
            }
            let row = records.next().unwrap().expect("missing primary event");
            assert_eq!(row.get::<_, u32>(0).unwrap(), e.id.0);
            assert_eq!(row.get::<_, u64>(1).unwrap(), e.tick);
            assert_eq!(row.get::<_, i64>(2).unwrap(), e.severity as i64);
            assert_eq!(row.get::<_, String>(3).unwrap(), e.kind_name());
            assert_eq!(row.get::<_, Option<i32>>(4).unwrap(), e.at.map(|p| p.x));
            assert_eq!(row.get::<_, Option<i32>>(5).unwrap(), e.at.map(|p| p.y));
            assert_eq!(row.get::<_, Option<i32>>(6).unwrap(), e.at.map(|p| p.z));
            assert_eq!(
                row.get::<_, String>(7).unwrap(),
                serde_json::to_string(&e.kind).unwrap()
            );
        }
        assert!(records.next().unwrap().is_none());
    }
    assert!(full.session.write_pending().unwrap().is_empty());
}

#[test]
fn a_failed_first_write_produces_no_installable_session() {
    let job = Job::spawn(|_| {
        let chronicle = Chronicle::in_memory()?;
        chronicle.conn.execute_batch(
            "CREATE TRIGGER refuse BEFORE INSERT ON real_history BEGIN
             SELECT RAISE(ABORT, 'initial record refused'); END;",
        )?;
        let mut setup = request().setup;
        setup.realm_years = 0;
        setup.history_years = 0;
        let draft = World::from_setup(&setup);
        assert!(!draft.events.pending.is_empty());
        Ok((record(draft, chronicle)?, Frame::default()))
    })
    .unwrap();
    let Err(error) = job.finish() else {
        panic!("published a partial chronicle")
    };
    assert!(format!("{error:#}").contains("initial record refused"));
}

#[test]
fn failed_worker_does_not_reveal_a_completed_preview_as_ready() {
    let job = Job::spawn(|slot| {
        *slot.lock().unwrap() = Some(Frame {
            phase: "opening",
            ..Frame::default()
        });
        panic!("forced worker failure")
    })
    .unwrap();
    let Err(error) = job.finish() else {
        panic!("installed a failed draft")
    };
    assert!(error.to_string().contains("worker stopped"));
}
