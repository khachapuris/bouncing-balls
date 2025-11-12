extern crate glutin_window;
extern crate graphics;
extern crate opengl_graphics;
extern crate piston;

use glutin_window::GlutinWindow as Window;
use opengl_graphics::{GlGraphics, OpenGL};
use piston::event_loop::{EventSettings, Events};
use piston::input::{RenderArgs, RenderEvent, UpdateArgs, UpdateEvent};
use piston::window::WindowSettings;

use std::f32;
use std::rc::{Rc, Weak};
use std::cell::RefCell;

static SCR_WIDTH: u32 = 1000;
static SCR_HEIGHT: u32 = 1000;

static TOTAL_BALLS: usize = 1;

struct App {
    gl: GlGraphics,
    balls: [Rc<RefCell<Ball>>; TOTAL_BALLS],
}

#[derive(Clone)]
#[derive(Debug)]
enum Hittable {
    Ball(Weak<RefCell<Ball>>),
    Wall(Wall),
}

#[derive(Debug)]
struct Ball {
    pos_x: f32,
    pos_y: f32,
    vel_x: f32,
    vel_y: f32,
    radius: f32,
    color: [f32; 4],
    // Each ball stores its next collision
    collision: Option<Collision>,
}

#[derive(Debug)]
#[derive(Clone)]
struct Collision {
    time: f32,
    object: Hittable,
}

#[derive(Clone)]
#[derive(Debug)]
enum Wall {
    Vertical,
    Horisontal,
}

impl App {
    fn new(gl: GlGraphics, balls: [Rc<RefCell<Ball>>; TOTAL_BALLS]) -> App {
        for ball in balls.iter() {
            let ver_time = ball.borrow().hits_wall(&Wall::Vertical);
            let hor_time = ball.borrow().hits_wall(&Wall::Horisontal);

            let wall_coll = if ver_time < hor_time {
                Collision {
                    time: ver_time,
                    object: Hittable::Wall(Wall::Vertical),
                }
            } else {
                Collision {
                    time: hor_time,
                    object: Hittable::Wall(Wall::Horisontal),
                }
            };

            let collision = balls.iter().fold(wall_coll, |min_coll, ball2| {
                let ball_time = ball.borrow().hits_ball(&ball2.borrow());
                if min_coll.time > ball_time {
                    Collision {
                        time: ball_time,
                        object: Hittable::Ball(Rc::downgrade(ball2))
                    }
                } else {
                    min_coll
                }
            }).into();
            
            ball.borrow_mut().collision = collision;
        }
        App { gl, balls }
    }

    fn calculate_collisions(&self, ball: &Rc<RefCell<Ball>>) {
        let ver_time = ball.borrow().hits_wall(&Wall::Vertical);
        let hor_time = ball.borrow().hits_wall(&Wall::Horisontal);

        let wall_coll = if ver_time < hor_time {
            Collision {
                time: ver_time,
                object: Hittable::Wall(Wall::Vertical),
            }
        } else {
            Collision {
                time: hor_time,
                object: Hittable::Wall(Wall::Horisontal),
            }
        };
        let coll = self.balls.iter().fold(wall_coll, |min_coll, ball2| {
            let ball_time = ball.borrow().hits_ball(&ball2.borrow());
            if ball2.borrow().collision.clone().unwrap().time > ball_time {
                ball2.borrow_mut().collision = Collision {
                    time: ball_time,
                    object: Hittable::Ball(Rc::downgrade(ball2))
                }.into()
            }
            if ball_time > min_coll.time {
                Collision {
                    time: ball_time,
                    object: Hittable::Ball(Rc::downgrade(&ball)),
                }
            } else {
                min_coll
            }
        });
        ball.borrow_mut().collision = Some(coll);
    }

    /// Render the app
    fn render(&mut self, args: &RenderArgs) {
        use graphics::*;

        self.gl.draw(args.viewport(), |c, gl| {
            // Clear the screen
            clear(graphics::color::PURPLE, gl);

            // Draw each ball on the screen
            for ball in self.balls.iter() {
                let ball = ball.borrow();
                let ball_location = ellipse::circle(
                    ball.pos_x as f64,
                    ball.pos_y as f64,
                    ball.radius as f64
                );
                ellipse(
                    ball.color,
                    ball_location,
                    c.transform,
                    gl
                );
            }
        })
    }

    fn update(&mut self, _args: &UpdateArgs) {
        let mut time_left = 1.0;
        let mut looping_threshold = 1000;
        loop {
            // Find the first ball to collide
            let first_coll_option = self.balls.iter()
                .fold(None, |min: Option<Collision>, ball| {
                let coll = ball.borrow().collision.clone().unwrap();
                if coll.time > time_left { return min }
                match min {
                    Some(min_coll) if min_coll.time > coll.time => Some(coll),
                    Some(min_coll) => Some(min_coll),
                    None => Some(coll),
                }
                });
            // Exit the loop if there is no such ball
            let Some(first_coll) = first_coll_option else { break };
            // If there is one, roll all the balls and perform the collision
            for ball in self.balls.iter() {
                ball.borrow_mut().roll(first_coll.time);
            }
            match first_coll.object {
                Hittable::Ball(_) => (),
                Hittable::Wall(ref wall) => {
                    println!("BAM! Ball crashes into wall.");
                    ball.borrow_mut().bounce_against_wall(&wall);
                    self.calculate_collisions(ball);
                }
            }
            time_left -= first_coll.time;
            // Some safety against eternal loops
            if looping_threshold < 0 { 
                for ball in self.balls.iter() {
                    let (pos_x, pos_y) = (ball.borrow().pos_x, ball.borrow().pos_y);
                    println!("{}, {}", pos_x, pos_y);
                }
                panic!("The program entered an eternal loop!")
            };
            looping_threshold -= 1;
        }
        for ball in self.balls.iter_mut() {
            ball.borrow_mut().roll(time_left);
        }
    }
    /*
    fn update(&mut self, _args: &UpdateArgs) {
        let mut inner_time = 0.0;
        for ball in self.balls.iter() {
            if coll.occurs_now(1.0) {
                let ball1 = coll.first.upgrade().unwrap();
                match &coll.second {
                    Hittable::Ball(_) => {
                        // Clash the two balls
                    },
                    Hittable::Wall(wall) => {
                        self.roll_balls(coll.time - inner_time);
                        ball1.bounce_against_wall(&wall);
                    }
                };
                inner_time += coll.time;
            } else {
                self.roll_balls(1.0 - inner_time);
                break;
            }
        }
        for coll in self.collisions.iter_mut() {
            coll.time -= 1.0;
        }
    }
    */
}

impl Ball {
    /// Move the ball for a given period of time
    fn roll(&mut self, period: f32) {
        self.pos_x = self.pos_x + self.vel_x * period;
        self.pos_y = self.pos_y + self.vel_y * period;
        if let Some(coll) = &mut self.collision {
            coll.time -= period;
        }
    }

    /// Calculate how mush time it will take for a ball to hit a certain wall
    fn hits_wall(&self, wall: &Wall) -> f32 {
        let pos_x = self.pos_x;
        let pos_y = self.pos_y;
        let vel_x = self.vel_x;
        let vel_y = self.vel_y;
        let radius = self.radius;

        let time = match wall {
            Wall::Vertical => {
                if vel_x == 0.0 {
                    f32::INFINITY
                } else {
                    let sol = SCR_WIDTH as f32 - (pos_x + radius) / vel_x;
                    if sol >= 0.0 { sol } else { f32::INFINITY }
                }
            },
            Wall::Horisontal => {
                if vel_y == 0.0 {
                    f32::INFINITY
                } else {
                    let sol = SCR_WIDTH as f32 - (pos_y + radius) / vel_y;
                    if sol >= 0.0 { sol } else { f32::INFINITY }
                }
            },
        };
        time
    }

    /// Calculate how much time will it take for to balls to hit each other
    fn hits_ball(&self, other: &Ball) -> f32 {
        // Calculate relative ball properties
        let vx = self.vel_x - other.vel_x;
        let vy = self.vel_y - other.vel_y;
        let px = self.pos_x - other.pos_x;
        let py = self.pos_y - other.pos_y;
        let r = self.radius + other.radius;

        // These will be used in the computation
        let a = vx * vx + vy * vy;
        let b = vx * py + vy * px;

        // Half the discriminant for finding time
        let discriminant1 = a * r * r - b * b;

        // Finally, the answer
        let time = if discriminant1 >= 0.0 {
            let sol = (-(vx * px + vy * py) - discriminant1.sqrt()) / a;
            if sol <= 0.0 { f32::INFINITY } else { sol }
        } else { f32::INFINITY };
        time
    }

    /// Change the position and velocity of the ball when it hits a wall
    fn bounce_against_wall(&mut self, wall: &Wall) {
        match wall {
            Wall::Vertical => {
                self.vel_x = -self.vel_x
            },
            Wall::Horisontal => self.vel_y = -self.vel_y,
        }
    }
}

impl Collision {
    fn occurs_now(&self, period: f32) -> bool {
        self.time < period
    }

    fn update_time(&mut self, period: f32) {
        self.time -= period;
    }
}

fn main() {
    let ball = Ball {
        pos_x: 100.0,
        pos_y: 200.0,
        vel_x: 1.0,
        vel_y: 0.0,
        radius: 100.0,
        color: graphics::color::CYAN,
        collision: None,
    };

    // Change this to OpenGL::V2_1 if not working.
    let opengl = OpenGL::V3_2;

    // Create a Glutin window.
    let mut window: Window = WindowSettings::new("Bouncing balls", [SCR_WIDTH, SCR_HEIGHT])
        .graphics_api(opengl)
        .exit_on_esc(true)
        .build()
        .unwrap();

    // Create a new game and run it.
    let mut app = App::new (
        GlGraphics::new(opengl),
        [Rc::new(RefCell::new(ball))],
    );

    let mut events = Events::new(EventSettings::new());
    while let Some(e) = events.next(&mut window) {
        if let Some(args) = e.render_args() {
            app.render(&args);
        }

        if let Some(args) = e.update_args() {
            app.update(&args);
        }
    }
}
