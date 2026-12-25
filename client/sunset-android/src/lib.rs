use horizon_mod_sdk::{
    Mod, Registration,
    game::{self},
    hud::{self, Corner, Line},
    input::{self, Click, Event},
    storage, ui, world,
};

const SETTINGS_FILE: &str = "settings";
const MENU_KEY: &str = "key.keyboard.right.shift";
const HUD_WHITE: u32 = 0xFFFFFF;
const HUD_GOLD: u32 = 0xFFAA00;
const HUD_GREEN: u32 = 0x55FF55;

#[derive(Clone, Debug, PartialEq)]
struct Settings {
    coordinates: bool,
    target_block: bool,
    clock: bool,
    vitals: bool,
    held_item: bool,
    flight_speed: bool,
    speed: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            coordinates: true,
            target_block: false,
            clock: true,
            vitals: true,
            held_item: false,
            flight_speed: false,
            speed: 0.1,
        }
    }
}

impl Settings {
    fn parse(bytes: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
        let mut lines = text.lines();
        if lines.next() != Some("sunset-android-v1") {
            return Err("unsupported settings version".into());
        }

        let mut settings = Self::default();
        for line in lines {
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| format!("invalid setting {line:?}"))?;
            match key {
                "coordinates" => settings.coordinates = parse_bool(key, value)?,
                "target_block" => settings.target_block = parse_bool(key, value)?,
                "clock" => settings.clock = parse_bool(key, value)?,
                "vitals" => settings.vitals = parse_bool(key, value)?,
                "held_item" => settings.held_item = parse_bool(key, value)?,
                "flight_speed" => settings.flight_speed = parse_bool(key, value)?,
                "speed" => {
                    let speed = value
                        .parse::<f32>()
                        .map_err(|error| format!("invalid flight speed: {error}"))?;
                    if !speed.is_finite() || !(0.01..=50.0).contains(&speed) {
                        return Err("flight speed must be from 0.01 to 50".into());
                    }
                    settings.speed = speed;
                }
                _ => return Err(format!("unknown setting {key:?}")),
            }
        }
        Ok(settings)
    }

    fn serialize(&self) -> String {
        format!(
            "sunset-android-v1\ncoordinates={}\ntarget_block={}\nclock={}\nvitals={}\nheld_item={}\nflight_speed={}\nspeed={}\n",
            self.coordinates,
            self.target_block,
            self.clock,
            self.vitals,
            self.held_item,
            self.flight_speed,
            self.speed
        )
    }

    fn toggle(&mut self, setting: Toggle) {
        match setting {
            Toggle::Coordinates => self.coordinates = !self.coordinates,
            Toggle::TargetBlock => self.target_block = !self.target_block,
            Toggle::Clock => self.clock = !self.clock,
            Toggle::Vitals => self.vitals = !self.vitals,
            Toggle::HeldItem => self.held_item = !self.held_item,
            Toggle::FlightSpeed => self.flight_speed = !self.flight_speed,
        }
    }
}

fn parse_bool(name: &str, value: &str) -> Result<bool, String> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("{name} must be true or false")),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Toggle {
    Coordinates,
    TargetBlock,
    Clock,
    Vitals,
    HeldItem,
    FlightSpeed,
}

struct SunsetAndroid {
    settings: Settings,
    menu_open: bool,
    menu_pending_open: bool,
    menu_screen_visible: bool,
    last_hud: Vec<Line>,
}

impl SunsetAndroid {
    fn persist(&self) -> Result<(), String> {
        storage::set(SETTINGS_FILE, self.settings.serialize().as_bytes())
    }

    fn save_after_change(&self) {
        if let Err(error) = self.persist() {
            horizon_mod_sdk::warn(&format!("Could not save Sunset settings: {error}"));
        }
    }

    fn toggle(&mut self, setting: Toggle) {
        self.settings.toggle(setting);
        self.save_after_change();
    }

    fn update_hud(&mut self) {
        let Some(player) = game::get_player() else {
            self.last_hud.clear();
            hud::clear();
            world::set_flying_speed(None);
            return;
        };

        let mut lines = Vec::new();
        if self.settings.coordinates {
            lines.push(Line {
                text: format!("{:.1}  {:.1}  {:.1}", player.x, player.y, player.z),
                color: HUD_WHITE,
            });
            lines.push(Line {
                text: format!("{} | {}", facing(player.yaw), player.dimension),
                color: HUD_GOLD,
            });
        }
        if self.settings.clock
            && let Some(clock) = game::get_clock()
        {
            lines.push(Line {
                text: time_of_day(clock.day_time),
                color: HUD_WHITE,
            });
        }
        if self.settings.vitals {
            lines.push(Line {
                text: format!("Health {:.0}  Food {}", player.health, player.food),
                color: HUD_WHITE,
            });
        }
        if self.settings.held_item {
            let held = input::held()
                .map(|item| format!("{} x{}", item.id, item.count))
                .unwrap_or_else(|| "Empty hand".into());
            lines.push(Line {
                text: held,
                color: HUD_WHITE,
            });
        }
        if self.settings.target_block {
            if let Some(hit) = world::raycast(64.0) {
                lines.push(Line {
                    text: format!(
                        "{}  {} {} {}",
                        hit.block, hit.block_x, hit.block_y, hit.block_z
                    ),
                    color: HUD_GREEN,
                });
            } else {
                lines.push(Line {
                    text: "No block in reach".into(),
                    color: HUD_GREEN,
                });
            }
        }
        if lines != self.last_hud {
            if lines.is_empty() {
                hud::clear();
            } else {
                hud::set_panel(Corner::TopLeft, &lines);
            }
            self.last_hud = lines;
        }

        world::set_flying_speed(
            (self.settings.flight_speed && game::player_flying()).then_some(self.settings.speed),
        );
    }

    fn open_menu(&mut self) {
        self.menu_open = true;
        self.menu_pending_open = true;
    }

    fn handle_click(&mut self, click: Click) {
        match menu_action(click) {
            Some(MenuAction::Toggle(setting)) => {
                self.toggle(setting);
            }
            Some(MenuAction::AdjustFlightSpeed(increase)) => {
                self.settings.speed = adjusted_flight_speed(self.settings.speed, increase);
                self.save_after_change();
            }
            Some(MenuAction::Close) => {
                self.close_menu();
            }
            None => {}
        }
    }

    fn close_menu(&mut self) {
        self.menu_open = false;
        self.menu_pending_open = false;
        self.menu_screen_visible = false;
        ui::close();
    }

    fn screen_closed(&mut self) {
        if self.menu_screen_visible {
            self.menu_open = false;
            self.menu_pending_open = false;
            self.menu_screen_visible = false;
        } else if self.menu_open {
            self.menu_pending_open = true;
        }
    }

    fn run_command(&mut self, name: &str, args: &str) -> Result<Option<String>, String> {
        if name.eq_ignore_ascii_case("coords") {
            self.toggle(Toggle::Coordinates);
            return Ok(Some(format!(
                "Coordinates HUD {}",
                enabled(self.settings.coordinates)
            )));
        }

        let mut words = args.split_whitespace();
        let command = words.next().unwrap_or("help").to_ascii_lowercase();
        match command.as_str() {
            "menu" => {
                self.open_menu();
                Ok(Some("Opening Sunset settings".into()))
            }
            "coords" => self.toggle_command(Toggle::Coordinates, "Coordinates HUD"),
            "target" => self.toggle_command(Toggle::TargetBlock, "Block target HUD"),
            "clock" => self.toggle_command(Toggle::Clock, "Clock HUD"),
            "vitals" => self.toggle_command(Toggle::Vitals, "Health/food HUD"),
            "held" => self.toggle_command(Toggle::HeldItem, "Held item HUD"),
            "flight" => self.toggle_command(Toggle::FlightSpeed, "Flight speed"),
            "speed" => {
                let speed = words
                    .next()
                    .ok_or("Usage: /sunset speed <0.01..50>")?
                    .parse::<f32>()
                    .map_err(|error| format!("Invalid speed: {error}"))?;
                if !speed.is_finite() || !(0.01..=50.0).contains(&speed) {
                    return Err("Speed must be from 0.01 to 50".into());
                }
                self.settings.speed = speed;
                self.save_after_change();
                Ok(Some(format!("Flight speed set to {speed:.2}")))
            }
            "status" => Ok(Some(format!(
                "coords={} target={} clock={} vitals={} held={} flight={} speed={:.2}",
                enabled(self.settings.coordinates),
                enabled(self.settings.target_block),
                enabled(self.settings.clock),
                enabled(self.settings.vitals),
                enabled(self.settings.held_item),
                enabled(self.settings.flight_speed),
                self.settings.speed
            ))),
            "help" => Ok(Some(
                "/sunset menu|status|coords|target|clock|vitals|held|flight|speed <0.01..50>"
                    .into(),
            )),
            other => Err(format!(
                "Unknown Sunset command {other:?}; try /sunset help"
            )),
        }
    }

    fn toggle_command(&mut self, setting: Toggle, label: &str) -> Result<Option<String>, String> {
        self.toggle(setting);
        let is_enabled = match setting {
            Toggle::Coordinates => self.settings.coordinates,
            Toggle::TargetBlock => self.settings.target_block,
            Toggle::Clock => self.settings.clock,
            Toggle::Vitals => self.settings.vitals,
            Toggle::HeldItem => self.settings.held_item,
            Toggle::FlightSpeed => self.settings.flight_speed,
        };
        Ok(Some(format!("{label} {}", enabled(is_enabled))))
    }

    fn handle_event(&mut self, event: Event) {
        match event {
            Event::KeyDown(key) if key == MENU_KEY => {
                if self.menu_open {
                    self.close_menu();
                } else {
                    self.open_menu();
                }
            }
            Event::KeyDown(key) if self.menu_open && key == "key.keyboard.escape" => {
                self.close_menu();
            }
            Event::ScreenClick(click) if self.menu_open => self.handle_click(click),
            Event::ScreenClosed => {
                self.screen_closed();
                ui::close();
            }
            _ => {}
        }
    }
}

impl Mod for SunsetAndroid {
    fn init() -> Result<(Self, Registration), String> {
        input::register_key("sunset.menu", "Open Sunset menu", MENU_KEY);
        let settings = match storage::get(SETTINGS_FILE) {
            Some(bytes) => match Settings::parse(&bytes) {
                Ok(settings) => settings,
                Err(error) => {
                    horizon_mod_sdk::warn(&format!(
                        "Ignoring invalid Sunset settings and using defaults: {error}"
                    ));
                    Settings::default()
                }
            },
            None => Settings::default(),
        };
        Ok((
            Self {
                settings,
                menu_open: false,
                menu_pending_open: false,
                menu_screen_visible: false,
                last_hud: Vec::new(),
            },
            Registration::new()
                .command("sunset")
                .command("coords")
                .on_tick()
                .on_frame(),
        ))
    }

    fn tick(&mut self, _tick: u64) {
        let open_menu = std::mem::take(&mut self.menu_pending_open);
        for event in input::poll() {
            self.handle_event(event);
        }
        self.update_hud();
        if self.menu_open && (open_menu || self.menu_screen_visible) {
            draw_menu(&self.settings);
        }
    }

    fn frame(&mut self, _seconds: f32) {
        if self.menu_open && ui::cursor().is_some() {
            self.menu_screen_visible = true;
            draw_menu(&self.settings);
        }
    }

    fn command(&mut self, name: &str, args: &str) -> Result<Option<String>, String> {
        self.run_command(name, args)
    }
}

fn enabled(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

fn facing(yaw: f32) -> &'static str {
    let quadrant = (yaw / 90.0 + 0.5).floor() as i32 & 3;
    ["South", "West", "North", "East"][quadrant as usize]
}

fn time_of_day(day_time: u64) -> String {
    let day = day_time / 24_000 + 1;
    let ticks = day_time % 24_000;
    let hour = (ticks / 1_000 + 6) % 24;
    let minute = ticks % 1_000 * 60 / 1_000;
    format!("Day {day}, {hour:02}:{minute:02}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuAction {
    Toggle(Toggle),
    AdjustFlightSpeed(bool),
    Close,
}

const MENU_PANEL_X: f32 = -160.0;
const MENU_PANEL_Y: f32 = -224.0;
const MENU_BUTTON_X_MIN: f32 = -152.0;
const MENU_BUTTON_X_MAX: f32 = 152.0;
const MENU_ROW_START: f32 = MENU_PANEL_Y + 60.0;
const MENU_ROW_STEP: f32 = 42.0;
const MENU_BUTTON_HEIGHT: f32 = 38.0;

fn menu_action(click: Click) -> Option<MenuAction> {
    if click.button != 0 || !click.x.is_finite() || !click.y.is_finite() {
        return None;
    }
    if !(MENU_BUTTON_X_MIN..=MENU_BUTTON_X_MAX).contains(&click.x) {
        return None;
    }
    let offset = click.y - MENU_ROW_START;
    if offset < 0.0 {
        return None;
    }
    let row = (offset / MENU_ROW_STEP).floor() as i32;
    if offset - row as f32 * MENU_ROW_STEP >= MENU_BUTTON_HEIGHT {
        return None;
    }
    match row {
        0 => Some(MenuAction::Toggle(Toggle::Coordinates)),
        1 => Some(MenuAction::Toggle(Toggle::TargetBlock)),
        2 => Some(MenuAction::Toggle(Toggle::Clock)),
        3 => Some(MenuAction::Toggle(Toggle::Vitals)),
        4 => Some(MenuAction::Toggle(Toggle::HeldItem)),
        5 => Some(MenuAction::Toggle(Toggle::FlightSpeed)),
        6 => Some(MenuAction::AdjustFlightSpeed(false)),
        7 => Some(MenuAction::AdjustFlightSpeed(true)),
        8 => Some(MenuAction::Close),
        _ => None,
    }
}

fn adjusted_flight_speed(speed: f32, increase: bool) -> f32 {
    let adjustment = if increase { 0.1 } else { -0.1 };
    (speed + adjustment).clamp(0.01, 50.0)
}

fn draw_menu(settings: &Settings) {
    let options = [
        (
            format!("Coordinates: {}", enabled(settings.coordinates)),
            settings.coordinates,
        ),
        (
            format!("Block target: {}", enabled(settings.target_block)),
            settings.target_block,
        ),
        (
            format!("Clock: {}", enabled(settings.clock)),
            settings.clock,
        ),
        (
            format!("Health and food: {}", enabled(settings.vitals)),
            settings.vitals,
        ),
        (
            format!("Held item: {}", enabled(settings.held_item)),
            settings.held_item,
        ),
        (
            format!("Creative flight: {}", enabled(settings.flight_speed)),
            settings.flight_speed,
        ),
        (
            format!(
                "Flight speed -  ({:.2})",
                adjusted_flight_speed(settings.speed, false)
            ),
            false,
        ),
        (
            format!(
                "Flight speed +  ({:.2})",
                adjusted_flight_speed(settings.speed, true)
            ),
            false,
        ),
        ("Done".into(), false),
    ];
    let height = MENU_ROW_START - MENU_PANEL_Y + options.len() as f32 * MENU_ROW_STEP + 10.0;
    let mut draws = vec![
        ui::Draw::Fill((
            ui::Rect {
                x: MENU_PANEL_X,
                y: MENU_PANEL_Y,
                w: 320.0,
                h: height,
            },
            0xFF171E2B,
        )),
        ui::Draw::Text((
            "SUNSET".into(),
            ui::Point {
                x: 0.0,
                y: MENU_PANEL_Y + 10.0,
            },
            0xFFFFB347,
            true,
        )),
        ui::Draw::Text((
            "Tap a row to change a setting".into(),
            ui::Point {
                x: MENU_PANEL_X + 16.0,
                y: MENU_PANEL_Y + 30.0,
            },
            0xFFC6D0E0,
            false,
        )),
    ];
    for (index, (label, active)) in options.into_iter().enumerate() {
        let y = MENU_ROW_START + index as f32 * MENU_ROW_STEP;
        draws.push(ui::Draw::Fill((
            ui::Rect {
                x: MENU_BUTTON_X_MIN,
                y,
                w: MENU_BUTTON_X_MAX - MENU_BUTTON_X_MIN,
                h: MENU_BUTTON_HEIGHT,
            },
            if index == 8 {
                0xFF3A4658
            } else if active {
                0xFF28513E
            } else if index >= 6 {
                0xFF30445A
            } else {
                0xFF263244
            },
        )));
        draws.push(ui::Draw::Text((
            label,
            ui::Point {
                x: MENU_BUTTON_X_MIN + 10.0,
                y: y + 12.0,
            },
            0xFFFFFFFF,
            false,
        )));
    }
    ui::show(&draws);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facing_matches_horizon_yaw_convention() {
        assert_eq!(facing(0.0), "South");
        assert_eq!(facing(90.0), "West");
        assert_eq!(facing(-180.0), "North");
        assert_eq!(facing(-90.0), "East");
    }

    #[test]
    fn settings_round_trip_and_reject_invalid_speed() {
        let settings = Settings {
            coordinates: false,
            target_block: true,
            clock: false,
            vitals: true,
            held_item: false,
            flight_speed: true,
            speed: 2.5,
        };
        assert_eq!(
            Settings::parse(settings.serialize().as_bytes()).unwrap(),
            settings
        );
        assert!(Settings::parse(b"sunset-android-v1\ncoordinates=true\nspeed=NaN\n").is_err());
    }

    #[test]
    fn menu_ignores_non_primary_and_out_of_bounds_clicks() {
        assert_eq!(
            menu_action(Click {
                x: -140.0,
                y: -146.0,
                button: 0,
            }),
            Some(MenuAction::Toggle(Toggle::Coordinates))
        );
        assert_eq!(
            menu_action(Click {
                x: -140.0,
                y: -146.0,
                button: 1,
            }),
            None
        );
        assert_eq!(
            menu_action(Click {
                x: 156.0,
                y: -146.0,
                button: 0,
            }),
            None
        );
        assert_eq!(
            menu_action(Click {
                x: -140.0,
                y: -125.0,
                button: 0,
            }),
            None
        );
    }

    #[test]
    fn mobile_menu_controls_flight_speed_and_done() {
        assert_eq!(
            menu_action(Click {
                x: -140.0,
                y: 107.0,
                button: 0,
            }),
            Some(MenuAction::AdjustFlightSpeed(false))
        );
        assert_eq!(
            menu_action(Click {
                x: -140.0,
                y: 149.0,
                button: 0,
            }),
            Some(MenuAction::AdjustFlightSpeed(true))
        );
        assert_eq!(
            menu_action(Click {
                x: -140.0,
                y: 191.0,
                button: 0,
            }),
            Some(MenuAction::Close)
        );
    }

    #[test]
    fn flight_speed_menu_adjustment_stays_within_supported_range() {
        assert_eq!(adjusted_flight_speed(0.1, false), 0.01);
        assert_eq!(adjusted_flight_speed(49.95, true), 50.0);
        assert_eq!(adjusted_flight_speed(50.0, true), 50.0);
    }

    #[test]
    fn rejected_menu_open_is_retried_but_a_visible_menu_stays_closed() {
        let mut sunset = SunsetAndroid {
            settings: Settings::default(),
            menu_open: true,
            menu_pending_open: false,
            menu_screen_visible: false,
            last_hud: Vec::new(),
        };
        sunset.screen_closed();
        assert!(sunset.menu_open);
        assert!(sunset.menu_pending_open);

        sunset.menu_pending_open = false;
        sunset.menu_screen_visible = true;
        sunset.screen_closed();
        assert!(!sunset.menu_open);
        assert!(!sunset.menu_pending_open);
        assert!(!sunset.menu_screen_visible);
    }
}

horizon_mod_sdk::export_mod!(SunsetAndroid);
