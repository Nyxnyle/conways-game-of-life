use conways_game_of_life::{
    audio::ProceduralAudio,
    colors::{Rgba, cell_color},
    life::{Cell, World, neighbors},
};
use macroquad::prelude::*;

const STARTING_CELL_SIZE: f32 = 16.0;
const MIN_CELL_SIZE: f32 = 4.0;
const MAX_CELL_SIZE: f32 = 42.0;

struct App {
    world: World,
    audio: Option<ProceduralAudio>,
    cell_size: f32,
    camera: Vec2,
    running: bool,
    steps_per_second: f64,
    accumulator: f64,
}

impl App {
    fn new() -> Self {
        Self {
            world: World::from_cells(seed_pattern()),
            audio: ProceduralAudio::try_new(),
            cell_size: STARTING_CELL_SIZE,
            camera: vec2(-320.0, -220.0),
            running: true,
            steps_per_second: 8.0,
            accumulator: 0.0,
        }
    }

    fn update(&mut self) {
        self.handle_input();

        if self.running {
            self.accumulator += get_frame_time() as f64;
            let step_time = 1.0 / self.steps_per_second;
            while self.accumulator >= step_time {
                self.tick();
                self.accumulator -= step_time;
            }
        }
    }

    fn tick(&mut self) {
        let generation = self.world.step();
        if let Some(audio) = &self.audio {
            audio.play_changes(
                &generation.changes,
                self.world.age(),
                generation.alive.len(),
            );
        }
    }

    fn handle_input(&mut self) {
        let dt = get_frame_time();
        let camera_speed = 520.0 * dt * (self.cell_size / STARTING_CELL_SIZE).sqrt();

        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            self.camera.x -= camera_speed;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            self.camera.x += camera_speed;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            self.camera.y -= camera_speed;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            self.camera.y += camera_speed;
        }

        let (_, wheel_y) = mouse_wheel();
        if wheel_y != 0.0 {
            let before = self.mouse_world_position();
            self.cell_size = (self.cell_size + wheel_y * 1.5).clamp(MIN_CELL_SIZE, MAX_CELL_SIZE);
            let after = self.mouse_world_position();
            self.camera += before - after;
        }

        if is_key_pressed(KeyCode::Space) {
            self.running = !self.running;
        }
        if is_key_pressed(KeyCode::N) {
            self.tick();
        }
        if is_key_pressed(KeyCode::R) {
            self.world = World::from_cells(seed_pattern());
            self.camera = vec2(-320.0, -220.0);
        }
        if is_key_pressed(KeyCode::C) {
            self.world.clear();
        }
        if is_key_pressed(KeyCode::Equal) {
            self.steps_per_second = (self.steps_per_second + 2.0).min(40.0);
        }
        if is_key_pressed(KeyCode::Minus) {
            self.steps_per_second = (self.steps_per_second - 2.0).max(1.0);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let cell = self.mouse_cell();
            self.world.toggle(cell);
        }
    }

    fn mouse_world_position(&self) -> Vec2 {
        let (mouse_x, mouse_y) = mouse_position();
        vec2(mouse_x, mouse_y) + self.camera
    }

    fn mouse_cell(&self) -> Cell {
        let position = self.mouse_world_position();
        Cell::new(
            (position.x / self.cell_size).floor() as i32,
            (position.y / self.cell_size).floor() as i32,
        )
    }

    fn draw(&self) {
        clear_background(Color::new(0.025, 0.027, 0.04, 1.0));
        self.draw_grid();
        self.draw_cells();
        self.draw_hud();
    }

    fn draw_grid(&self) {
        if self.cell_size < 8.0 {
            return;
        }

        let top_left = self.screen_to_cell(vec2(0.0, 0.0));
        let bottom_right = self.screen_to_cell(vec2(screen_width(), screen_height()));
        let grid_color = Color::new(0.12, 0.13, 0.17, 0.38);

        for x in top_left.x - 1..=bottom_right.x + 1 {
            let screen_x = x as f32 * self.cell_size - self.camera.x;
            draw_line(screen_x, 0.0, screen_x, screen_height(), 1.0, grid_color);
        }
        for y in top_left.y - 1..=bottom_right.y + 1 {
            let screen_y = y as f32 * self.cell_size - self.camera.y;
            draw_line(0.0, screen_y, screen_width(), screen_y, 1.0, grid_color);
        }
    }

    fn draw_cells(&self) {
        let padding = (self.cell_size * 0.10).max(1.0);
        let size = (self.cell_size - padding * 2.0).max(1.0);

        for &cell in self.world.alive() {
            let x = cell.x as f32 * self.cell_size - self.camera.x + padding;
            let y = cell.y as f32 * self.cell_size - self.camera.y + padding;

            if x + size < 0.0 || y + size < 0.0 || x > screen_width() || y > screen_height() {
                continue;
            }

            let color = to_macroquad_color(cell_color(
                cell,
                self.world.age(),
                live_neighbor_count(cell, self.world.alive()),
            ));
            draw_rectangle(x, y, size, size, color);
        }
    }

    fn draw_hud(&self) {
        let status = if self.running { "running" } else { "paused" };
        let audio = if self.audio.is_some() {
            "audio"
        } else {
            "silent"
        };
        let text = format!(
            "Conway | {status} | gen {} | pop {} | {:.0} gps | {audio}",
            self.world.age(),
            self.world.alive().len(),
            self.steps_per_second
        );
        draw_text(&text, 18.0, 30.0, 24.0, Color::new(0.92, 0.94, 0.96, 1.0));
        draw_text(
            "Space pause  N step  R reseed  C clear  +/- speed  wheel zoom  WASD pan  click toggle",
            18.0,
            screen_height() - 22.0,
            18.0,
            Color::new(0.70, 0.76, 0.82, 1.0),
        );
    }

    fn screen_to_cell(&self, screen: Vec2) -> Cell {
        let world = screen + self.camera;
        Cell::new(
            (world.x / self.cell_size).floor() as i32,
            (world.y / self.cell_size).floor() as i32,
        )
    }
}

fn live_neighbor_count(cell: Cell, alive: &std::collections::HashSet<Cell>) -> u8 {
    neighbors(cell)
        .filter(|neighbor| alive.contains(neighbor))
        .count() as u8
}

fn to_macroquad_color(color: Rgba) -> Color {
    Color::new(color.r, color.g, color.b, color.a)
}

fn seed_pattern() -> Vec<Cell> {
    let mut cells = Vec::new();
    cells.extend(offset(&[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)], -9, -4));
    cells.extend(offset(
        &[(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1)],
        4,
        -2,
    ));
    cells.extend(offset(
        &[(0, 1), (1, 2), (2, 0), (2, 1), (2, 2), (2, 3), (2, 4)],
        -2,
        6,
    ));

    for _ in 0..90 {
        let x = macroquad::rand::gen_range(-32, 33);
        let y = macroquad::rand::gen_range(-20, 21);
        if macroquad::rand::gen_range(0, 100) < 32 {
            cells.push(Cell::new(x, y));
        }
    }

    cells
}

fn offset(pattern: &[(i32, i32)], dx: i32, dy: i32) -> Vec<Cell> {
    pattern
        .iter()
        .map(|&(x, y)| Cell::new(x + dx, y + dy))
        .collect()
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Conway's Game of Life".to_owned(),
        window_width: 1280,
        window_height: 800,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new();

    loop {
        app.update();
        app.draw();
        next_frame().await;
    }
}
