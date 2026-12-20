//! OST-1505: `tools/soak/run4.sh` reports a soak that crashed, a resume check that failed or could
//! not run, and a seed with too few ring saves, and does not summarise files an earlier run left
//! in the same output directory.
//!
//! The script runs here against a stand-in worktree: a `cargo` that builds nothing (it is found
//! first through `$HOME/.cargo/bin`, where the script looks) and an `ostrog` that is a few lines
//! of shell. Nothing is simulated, so only the script's own bookkeeping is under test. The stand-in
//! takes its faults from environment variables listing seeds.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Mutex;

/// A stand-in for `ostrog soak` and `ostrog resume`. A soak writes two ring saves holding ticks 100
/// and 200 and one `SOAK` line; a resume reads the tick from the save and adds `--ticks` to it, with a
/// digest that is a function of the tick alone, so a resume to the newer save's tick matches it.
const FAKE_OSTROG: &str = r#"#!/bin/sh
listed() { case " $2 " in *" $1 "*) return 0 ;; esac; return 1; }
cmd=$1; shift
case "$cmd" in
soak)
  while [ $# -gt 0 ]; do
    case "$1" in
      --seed) seed=$2; shift ;;
      --days) days=$2; shift ;;
      --ring) ring=$2; shift ;;
    esac
    shift
  done
  if listed "$seed" "$FAKE_SOAK_CRASHES"; then echo "SOAK seed $seed: worker crashed"; exit 3; fi
  saves=2
  if listed "$seed" "$FAKE_FEW_SAVES"; then saves=$FAKE_FEW_COUNT; fi
  n=0
  while [ "$n" -lt "$saves" ]; do
    echo $(( (n + 1) * 100 )) > "$ring.$n.hfsave"
    n=$((n + 1))
  done
  echo "SOAK seed $seed days $days: stand-in"
  ;;
resume)
  file=$1; shift
  ticks=0
  while [ $# -gt 0 ]; do
    case "$1" in --ticks) ticks=$2; shift ;; esac
    shift
  done
  seed=$(echo "$file" | sed 's/^ring_s\([0-9]*\)\..*/\1/')
  if listed "$seed" "$FAKE_RESUME_CRASHES"; then echo "resume failed" >&2; exit 4; fi
  tick=$(( $(cat "$file") + ticks ))
  digest="d$tick"
  if [ "$ticks" -gt 0 ] && listed "$seed" "$FAKE_RESUME_DIFFERS"; then digest="other"; fi
  echo "tick $tick digest $digest"
  ;;
esac
"#;

/// Scripts are written and then run; two threads doing that at once can start a child that still
/// holds a script open for writing ("text file busy"). One run at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

struct Stand {
    root: PathBuf,
}

impl Stand {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("ostrog-run4-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let bin = root.join("home/.cargo/bin");
        fs::create_dir_all(&bin).unwrap();
        executable(&bin.join("cargo"), "#!/bin/sh\nexit 0\n");
        let release = root.join("wt/target/release");
        fs::create_dir_all(&release).unwrap();
        executable(&release.join("ostrog"), FAKE_OSTROG);
        Stand { root }
    }

    fn out(&self) -> PathBuf {
        self.root.join("out")
    }

    /// Run the script for `seeds` (None = its default) with the stand-in's faults set.
    fn run4(&self, seeds: Option<&str>, faults: &[(&str, &str)]) -> Output {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/soak/run4.sh");
        let mut cmd = Command::new("bash");
        cmd.arg(script)
            .arg(self.root.join("wt"))
            .arg("30")
            .arg(self.out())
            .env("HOME", self.root.join("home"))
            .env("FAKE_FEW_COUNT", "1");
        match seeds {
            Some(s) => cmd.env("SEEDS", s),
            None => cmd.env_remove("SEEDS"),
        };
        for (k, v) in faults {
            cmd.env(k, v);
        }
        cmd.output().expect("bash runs the script")
    }
}

impl Drop for Stand {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn executable(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn describe(out: &Output) -> String {
    format!(
        "status {:?}\nstdout:\n{}\nstderr:\n{}",
        out.status.code(),
        text(&out.stdout),
        text(&out.stderr)
    )
}

#[test]
fn a_clean_run_prints_a_soak_and_a_resume_line_for_every_seed() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let stand = Stand::new("clean");
    let out = stand.run4(None, &[]);
    assert!(out.status.success(), "{}", describe(&out));
    let stdout = text(&out.stdout);
    for s in 1..=4 {
        let soak = format!("SOAK seed {s} days 30: stand-in");
        let resume = format!("RESUME seed {s}: same (100 ticks from ring_s{s}.0.hfsave)");
        assert!(
            stdout.lines().any(|l| l == soak),
            "{soak}\n{}",
            describe(&out)
        );
        assert!(
            stdout.lines().any(|l| l == resume),
            "{resume}\n{}",
            describe(&out)
        );
    }
}

#[test]
fn a_soak_that_crashes_fails_the_run() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let stand = Stand::new("crash");
    let out = stand.run4(None, &[("FAKE_SOAK_CRASHES", "2")]);
    assert!(!out.status.success(), "{}", describe(&out));
    // The other seeds still finish and print.
    let stdout = text(&out.stdout);
    assert!(stdout.contains("SOAK seed 1 days 30"), "{}", describe(&out));
    assert!(stdout.contains("RESUME seed 4: same"), "{}", describe(&out));
}

#[test]
fn a_resume_that_differs_fails_the_run() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let stand = Stand::new("differs");
    let out = stand.run4(None, &[("FAKE_RESUME_DIFFERS", "3")]);
    assert!(!out.status.success(), "{}", describe(&out));
    assert!(
        text(&out.stdout).contains("RESUME seed 3: DIFFERS"),
        "{}",
        describe(&out)
    );
}

#[test]
fn a_resume_that_cannot_run_fails_the_run() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let stand = Stand::new("resume-crash");
    let out = stand.run4(None, &[("FAKE_RESUME_CRASHES", "4")]);
    assert!(!out.status.success(), "{}", describe(&out));
}

#[test]
fn a_seed_with_fewer_than_two_ring_saves_fails_the_run() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    for (name, count) in [("one-save", "1"), ("no-save", "0")] {
        let stand = Stand::new(name);
        let out = stand.run4(None, &[("FAKE_FEW_SAVES", "3"), ("FAKE_FEW_COUNT", count)]);
        assert!(!out.status.success(), "{name}: {}", describe(&out));
        let stdout = text(&out.stdout);
        assert!(
            stdout.contains("RESUME seed 3: fewer than two saves"),
            "{name}: {}",
            describe(&out)
        );
        // The seeds that did save are still compared.
        assert!(
            stdout.contains("RESUME seed 1: same"),
            "{name}: {}",
            describe(&out)
        );
    }
}

#[test]
fn a_reused_directory_does_not_mix_in_an_earlier_runs_seeds() {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let stand = Stand::new("reuse");
    let first = stand.run4(Some("1 2 3 4"), &[]);
    assert!(first.status.success(), "{}", describe(&first));
    let second = stand.run4(Some("1 2"), &[]);
    assert!(second.status.success(), "{}", describe(&second));
    let stdout = text(&second.stdout);
    let soaks = stdout
        .lines()
        .filter(|l| l.starts_with("SOAK seed "))
        .count();
    let resumes = stdout
        .lines()
        .filter(|l| l.starts_with("RESUME seed "))
        .count();
    assert_eq!((soaks, resumes), (2, 2), "{}", describe(&second));
    for gone in ["s3.txt", "s4.txt", "ring_s3.0.hfsave", "ring_s4.1.hfsave"] {
        assert!(!stand.out().join(gone).exists(), "{gone} survived");
    }
}
