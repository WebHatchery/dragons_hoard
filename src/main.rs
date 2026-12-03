//! Dragon's Hoard — a play-money dragon-themed slot built on macroquad-toolkit.

use macroquad::prelude::*;
use macroquad_toolkit::capture;

use dragons_hoard::game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf("DRAGONS_HOARD", "Dragon's Hoard", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;

    // Random-play harness (§5.76): ten thousand arbitrary presses, checked
    // after every one. Before the capture branch because it is not a capture —
    // it draws nothing and exits with a code.
    if let Some(config) = dragons_hoard::game::drift::DriftConfig::from_env() {
        std::process::exit(game.drift(&config));
    }

    // Screenshot harness: when DRAGONS_HOARD_CAPTURE_PATH is set, seed the
    // requested scene, render deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("DRAGONS_HOARD") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            // A strip rather than a photograph when asked for one: a settled frame
            // cannot show a fault that only exists while something is moving
            // (§5.52), and the motion audit wants every frame rather than every
            // fourth one, so it rides along with the tiling.
            if let Some(strip) = capture::filmstrip::StripConfig::from_env("DRAGONS_HOARD") {
                capture::filmstrip::run_filmstrip(&config, &strip, |dt| {
                    game.update(dt);
                    game.draw();
                    game.observe_motion();
                })
                .await;
                game.finish_motion_audit();
                continue;
            }
            capture::run_capture_once(&config, |dt| {
                if macroquad_toolkit::menu::begin_frame() {
                    game.update(dt);
                    game.draw();
                    macroquad_toolkit::menu::end_frame();
                }
            })
            .await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        let dt = get_frame_time().min(0.1);
        if macroquad_toolkit::menu::begin_frame() {
            game.update(dt);
            game.draw();
            macroquad_toolkit::menu::end_frame();
        }
        while let Some(event) = macroquad_toolkit::menu::take_event() {
            game.handle_menu(event);
        }
        analytics.update(game.analytics_playing() && !macroquad_toolkit::menu::is_open());
        next_frame().await;
    }
}
