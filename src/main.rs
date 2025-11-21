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

static SCR_WIDTH: u32 = 1000;
static SCR_HEIGHT: u32 = 1000;

static TOTAL_BALLS: usize = 1;

/// Stores the state of the app
struct App {
    gl: GlGraphics,
    balls: [Ball; TOTAL_BALLS],
}

/// Used to create Ball objects
#[derive(Debug)]
struct BallBuilder {
    pos_x: f32,
    pos_y: f32,
    vel_x: f32,
    vel_y: f32,
    radius: f32,
    color: [f32; 4],
}

#[derive(Debug)]
struct Ball {
    pos_x: f32,
    pos_y: f32,
    vel_x: f32,
    vel_y: f32,
    radius: f32,
    color: [f32; 4],
    id: usize,
    coll_object: Hittable,
    coll_time: f32,
}

#[derive(Debug)]
#[derive(Copy, Clone)]
enum Wall {
    Vertical,
    Horisontal,
}

#[derive(Debug)]
enum Hittable {
    Ball(usize), // The ball's app_id
    Wall(Wall),
    None,
}

impl App {
    /// Create a new app
    fn new(gl: GlGraphics, balls: [BallBuilder; TOTAL_BALLS]) -> App {
        let balls = (0..TOTAL_BALLS).map(|b| {
            let ball = &balls[b];
            let ver_coll = ball.hits_wall(&Wall::Vertical);
            let hor_coll = ball.hits_wall(&Wall::Horisontal);
            let wall_tuple = (
                ver_coll.min(hor_coll),
                Hittable::Wall(if ver_coll < hor_coll {
                    Wall::Vertical
                } else {
                    Wall::Horisontal
                }),
            );
            let ball_tuple = balls.iter().fold(wall_tuple, |min, ball2| {
                let time = ball.hits_ball(ball2);
                if min.0 > time {
                    (time, Hittable::Ball(b))
                } else {
                    min
                }
            });
            Ball {
                pos_x: ball.pos_x,
                pos_y: ball.pos_y,
                vel_x: ball.vel_x,
                vel_y: ball.vel_y,
                radius: ball.radius,
                color: ball.color,
                id: b,
                coll_object: ball_tuple.1,
                coll_time: ball_tuple.0,
            }
        }).collect::<Vec<Ball>>().try_into().unwrap();
        App { gl, balls }
    }
    /// Render the app
    fn render(&mut self, args: &RenderArgs) {
        use graphics::*;

        self.gl.draw(args.viewport(), |c, gl| {
            // Clear the screen
            clear(graphics::color::PURPLE, gl);

            // Draw each ball on the screen
            for ball in self.balls.iter() {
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
    /// Update the app
    fn update(&mut self, args: &UpdateArgs) {
        let mut time_left = 1.0;
        let mut loop_threshold = 100; // Just in case of an endless loop

        while loop_threshold > 0 {
            let b: usize = self.balls.iter().fold(0, |m, ball| {
                if ball.coll_time > self.balls[m].coll_time {
                    m
                } else {
                    ball.id
                }
            });
            let coll_time = self.balls[b].coll_time;
            // println!("{}", coll_time);
            if coll_time > time_left { break }
            for ball in self.balls.iter_mut() {
                ball.roll(coll_time);
            }
            match self.balls[b].coll_object {
                Hittable::Ball(_) => todo!("Implement ball collisions"),
                Hittable::Wall(wall) => {
                    println!("HEY! The ball actually hit the wall! AMAZING!");
                    // Bounce the ball against the wall
                    self.balls[b].bounce_against_wall(&wall);
                    // Find & save the next collision
                    let ver_coll = self.balls[b].hits_wall(&Wall::Vertical);
                    let hor_coll = self.balls[b].hits_wall(&Wall::Horisontal);
                    self.balls[b].coll_time = ver_coll.min(hor_coll);
                    self.balls[b].coll_object = Hittable::Wall(
                        if ver_coll < hor_coll {
                            Wall::Vertical
                        } else {
                            Wall::Horisontal
                        }
                    );
                    for b2 in 0..TOTAL_BALLS {
                        let coll = self.balls[b].hits_ball(&self.balls[b2]);
                        if self.balls[b2].coll_time > coll {
                            self.balls[b2].coll_time = coll;
                            self.balls[b2].coll_object = Hittable::Ball(b);
                        }
                        if self.balls[b].coll_time > coll {
                            self.balls[b].coll_time = coll;
                            self.balls[b].coll_object = Hittable::Ball(b2);
                        }
                    }
                },
                Hittable::None => (),
            }
            time_left -= coll_time;
            loop_threshold -= 1;
        };

        for ball in self.balls.iter_mut() {
            ball.roll(time_left);
        }
    }
}

impl Ball {
    /// Move the ball for a given period of time
    fn roll(&mut self, period: f32) {
        self.pos_x = self.pos_x + self.vel_x * period;
        self.pos_y = self.pos_y + self.vel_y * period;
        self.coll_time -= period;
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
                    println!("Ball is moving parallel to the vertical wall");
                    f32::INFINITY
                } else {
                    let sol1 = (SCR_WIDTH as f32 - (pos_x + radius)) / vel_x;
                    let sol2 = (radius - pos_x) / vel_x;
                    println!("Ball will meet wall in {} or {}", sol1, sol2);
                    sol1.max(sol2)
                }
            },
            Wall::Horisontal => {
                if vel_y == 0.0 {
                    println!("Ball is moving parallel to the horisontal wall");
                    f32::INFINITY
                } else {
                    let sol1 = (SCR_WIDTH as f32 - (pos_y + radius)) / vel_y;
                    let sol2 = (radius - pos_y) / vel_y;
                    println!("Ball will meet wall in {} or {}", sol1, sol2);
                    sol1.max(sol2)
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
        println!("BOUNCING...");
        match wall {
            Wall::Vertical => self.vel_x = -self.vel_x,
            Wall::Horisontal => self.vel_y = -self.vel_y,
        }
    }
}

impl BallBuilder {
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
                    println!("Ball is moving parallel to the vertical wall");
                    f32::INFINITY
                } else {
                    let sol1 = (SCR_WIDTH as f32 - (pos_x + radius)) / vel_x;
                    let sol2 = (radius - pos_x) / vel_x;
                    println!("Ball will meet wall in {} or {}", sol1, sol2);
                    sol1.max(sol2)
                }
            },
            Wall::Horisontal => {
                if vel_y == 0.0 {
                    println!("Ball is moving parallel to the horisontal wall");
                    f32::INFINITY
                } else {
                    let sol1 = (SCR_WIDTH as f32 - (pos_y + radius)) / vel_y;
                    let sol2 = (radius - pos_y) / vel_y;
                    println!("Ball will meet wall in {} or {}", sol1, sol2);
                    sol1.max(sol2)
                }
            },
        };
        time
    }

    /// Calculate how much time will it take for to balls to hit each other
    fn hits_ball(&self, other: &BallBuilder) -> f32 {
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

}

fn main() {
    let ball = BallBuilder {
        pos_x: 400.0,
        pos_y: 300.0,
        vel_x: 5.0,
        vel_y: 6.0,
        radius: 100.0,
        color: graphics::color::CYAN,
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
        [ball],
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
