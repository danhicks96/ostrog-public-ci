#!/usr/bin/env python3
"""Guard the real-client frame-time harness required by WP-06 slice 6.1."""

from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
HARNESS = ROOT / "tools" / "perf" / "frame_time.gd"
PLAN = ROOT / "docs" / "design-renderer.md"


def main() -> None:
    source = HARNESS.read_text(encoding="utf-8")
    required = (
        "DisplayServer.window_set_size(Vector2i(1920, 1080))",
        "DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)",
        "DisplayServer.window_get_size()",
        "DisplayServer.window_get_vsync_mode()",
        "RenderingServer.get_video_adapter_name()",
        'const CameraPath := preload("crowd_camera.gd")',
        "route.read(args[4], sim.size(), sim.z_range(), target_frames)",
        "tick_accum += delta * TICKS_PER_SEC * speed",
        "FRAME_TIME DIAGNOSTIC",
        "camera_phase,tile_x,tile_y,view_z",
        "RenderingServer.frame_post_draw",
        "Performance.TIME_PROCESS",
        'DisplayServer.get_name().to_lower() == "headless"',
        "var preceding_draw_us := previous_draw_us",
        "previous_draw_us = completed_draw_us",
        "var wall_ms := (completed_draw_us - preceding_draw_us) / 1000.0",
        "var process_to_draw_ms := (completed_draw_us - frame_start) / 1000.0",
        "if preceding_draw_us == 0:",
        "maxf(0.0, process_to_draw_ms - process_ms)",
        'ProjectSettings.get_setting("rendering/renderer/rendering_method", "unknown")',
        "sim.last_step_ms()",
        "refresh_accum > 0.05",
        "rendering forever without ever entering _measure_one_frame",
        "worker_busy_ms",
        '"PASS" if pass_gate',
        "output.store_line(\"frame,wall_ms,process_ms,render_wait_ms,sim_thread_ms,worker_busy_ms",
    )
    for needle in required:
        assert needle in source, f"frame-time harness lost requirement: {needle}"
    plan = PLAN.read_text(encoding="utf-8")
    assert "wall time between frames" in plan
    assert "95% of frames within 16.7 ms and none over 33 ms" in plan
    print("frame-time harness guard OK")


if __name__ == "__main__":
    main()
