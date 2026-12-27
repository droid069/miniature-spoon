use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent};

struct TrailPoint {
    x: f64,
    y: f64,
}

struct Target {
    x: f64,
    y: f64,
    radius: f64,
}

struct GameState {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    width: f64,
    height: f64,
    score: u32,
    speed_boost: f64,
    hue: f64,
    trail: Vec<TrailPoint>,
    target: Target,
    keys: [bool; 4], // up, down, left, right
    rng_state: u64,
}

impl GameState {
    fn new(width: f64, height: f64) -> Self {
        Self {
            x: width / 2.0,
            y: height / 2.0,
            vx: 3.2,
            vy: 2.4,
            width,
            height,
            score: 0,
            speed_boost: 0.0,
            hue: 195.0,
            trail: Vec::with_capacity(24),
            target: Target {
                x: width * 0.72,
                y: height * 0.35,
                radius: 14.0,
            },
            keys: [false; 4],
            rng_state: 0x9E37_79B9_7F4A_7C15,
        }
    }

    fn next_rand(&mut self) -> f64 {
        let mut z = self.rng_state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.rng_state = z;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        ((z >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn respawn_target(&mut self) {
        let pad = 40.0;
        self.target.x = pad + self.next_rand() * (self.width - pad * 2.0);
        self.target.y = pad + self.next_rand() * (self.height - pad * 2.0);
    }

    fn trigger_boost(&mut self) {
        self.speed_boost = 1.8;
    }

    fn update(&mut self) {
        let accel = 0.25;
        if self.keys[0] {
            self.vy -= accel;
        }
        if self.keys[1] {
            self.vy += accel;
        }
        if self.keys[2] {
            self.vx -= accel;
        }
        if self.keys[3] {
            self.vx += accel;
        }

        let mult = 1.0 + self.speed_boost;
        self.speed_boost *= 0.94;

        // Clamp velocity
        let max_v = 6.5;
        self.vx = self.vx.clamp(-max_v, max_v);
        self.vy = self.vy.clamp(-max_v, max_v);

        self.x += self.vx * mult;
        self.y += self.vy * mult;

        let r = 15.0;
        if self.x < r {
            self.x = r;
            self.vx = self.vx.abs();
        } else if self.x > self.width - r {
            self.x = self.width - r;
            self.vx = -self.vx.abs();
        }

        if self.y < r {
            self.y = r;
            self.vy = self.vy.abs();
        } else if self.y > self.height - r {
            self.y = self.height - r;
            self.vy = -self.vy.abs();
        }

        // Record motion trail
        self.trail.push(TrailPoint { x: self.x, y: self.y });
        if self.trail.len() > 22 {
            self.trail.remove(0);
        }

        // Collision with target orb
        let dx = self.x - self.target.x;
        let dy = self.y - self.target.y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < r + self.target.radius {
            self.score += 1;
            self.hue = (self.hue + 32.0) % 360.0;
            self.respawn_target();
        }
    }

    fn render(&self, ctx: &CanvasRenderingContext2d) {
        // Dark navy background with subtle trail fade
        ctx.set_fill_style_str("#0d1220");
        ctx.fill_rect(0.0, 0.0, self.width, self.height);

        // Subtle grid lines
        ctx.set_stroke_style_str("rgba(148, 163, 184, 0.08)");
        ctx.set_line_width(1.0);
        let step = 40.0;
        let mut gx = step;
        while gx < self.width {
            ctx.begin_path();
            ctx.move_to(gx, 0.0);
            ctx.line_to(gx, self.height);
            ctx.stroke();
            gx += step;
        }
        let mut gy = step;
        while gy < self.height {
            ctx.begin_path();
            ctx.move_to(0.0, gy);
            ctx.line_to(self.width, gy);
            ctx.stroke();
            gy += step;
        }

        // Draw target orb
        ctx.set_fill_style_str("#facc15");
        ctx.begin_path();
        let _ = ctx.arc(
            self.target.x,
            self.target.y,
            self.target.radius,
            0.0,
            std::f64::consts::TAU,
        );
        ctx.fill();

        // Draw motion trail
        let len = self.trail.len().max(1) as f64;
        for (i, pt) in self.trail.iter().enumerate() {
            let alpha = (i as f64 + 1.0) / len * 0.45;
            let radius = 4.0 + (i as f64 / len) * 10.0;
            ctx.set_fill_style_str(&format!("hsla({}, 85%, 60%, {:.2})", self.hue, alpha));
            ctx.begin_path();
            let _ = ctx.arc(pt.x, pt.y, radius, 0.0, std::f64::consts::TAU);
            ctx.fill();
        }

        // Draw player orb
        ctx.set_fill_style_str(&format!("hsl({}, 90%, 62%)", self.hue));
        ctx.begin_path();
        let _ = ctx.arc(self.x, self.y, 15.0, 0.0, std::f64::consts::TAU);
        ctx.fill();

        // Score HUD inside canvas
        ctx.set_fill_style_str("#e6eefc");
        ctx.set_font("bold 18px system-ui, sans-serif");
        let _ = ctx.fill_text(&format!("Score: {}", self.score), 16.0, 30.0);
    }
}

fn request_animation_frame(f: &Closure<dyn FnMut()>) {
    web_sys::window()
        .unwrap()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .unwrap();
}

#[wasm_bindgen(start)]
pub fn main() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;

    if let Some(status) = document.get_element_by_id("status") {
        status.set_text_content(Some("Running live in Rust + WebAssembly"));
    }

    let canvas = document
        .get_element_by_id("game-canvas")
        .ok_or("no canvas")?
        .dyn_into::<HtmlCanvasElement>()?;
    let ctx = canvas
        .get_context("2d")?
        .ok_or("no 2d context")?
        .dyn_into::<CanvasRenderingContext2d>()?;

    let state = Rc::new(RefCell::new(GameState::new(
        canvas.width() as f64,
        canvas.height() as f64,
    )));

    // Keyboard down listener
    {
        let st = state.clone();
        let on_down = Closure::<dyn FnMut(_)>::new(move |e: KeyboardEvent| {
            let mut s = st.borrow_mut();
            match e.key().as_str() {
                "ArrowUp" | "w" | "W" => s.keys[0] = true,
                "ArrowDown" | "s" | "S" => s.keys[1] = true,
                "ArrowLeft" | "a" | "A" => s.keys[2] = true,
                "ArrowRight" | "d" | "D" => s.keys[3] = true,
                " " => s.trigger_boost(),
                _ => {}
            }
        });
        window.add_event_listener_with_callback("keydown", on_down.as_ref().unchecked_ref())?;
        on_down.forget();
    }

    // Keyboard up listener
    {
        let st = state.clone();
        let on_up = Closure::<dyn FnMut(_)>::new(move |e: KeyboardEvent| {
            let mut s = st.borrow_mut();
            match e.key().as_str() {
                "ArrowUp" | "w" | "W" => s.keys[0] = false,
                "ArrowDown" | "s" | "S" => s.keys[1] = false,
                "ArrowLeft" | "a" | "A" => s.keys[2] = false,
                "ArrowRight" | "d" | "D" => s.keys[3] = false,
                _ => {}
            }
        });
        window.add_event_listener_with_callback("keyup", on_up.as_ref().unchecked_ref())?;
        on_up.forget();
    }

    // Click/tap boost listener on canvas
    {
        let st = state.clone();
        let on_click = Closure::<dyn FnMut()>::new(move || {
            st.borrow_mut().trigger_boost();
        });
        canvas.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())?;
        on_click.forget();
    }

    let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
    let g = f.clone();

    *g.borrow_mut() = Some(Closure::new(move || {
        {
            let mut s = state.borrow_mut();
            s.update();
            s.render(&ctx);
        }
        request_animation_frame(f.borrow().as_ref().unwrap());
    }));

    request_animation_frame(g.borrow().as_ref().unwrap());
    Ok(())
}
