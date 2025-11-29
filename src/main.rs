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

static TOTAL_BALLS: usize = 4;

/// Stores the state of the app
struct App {
    gl: GlGraphics,
    balls: [Ball<Collision>; TOTAL_BALLS],
}

#[derive(Debug)]
struct UndefinedCollision;

#[derive(Debug)]
struct Collision {
    self_id: usize,
    object: Hittable,
    time: f32,
}

#[derive(Debug)]
struct Ball<Tag> {
    pos_x: f32,
    pos_y: f32,
    vel_x: f32,
    vel_y: f32,
    radius: f32,
    mass: f32,
    color: [f32; 4],
    coll: Tag,
}

#[derive(Debug)]
#[derive(Copy, Clone)]
enum Wall {
    Vertical,
    Horisontal,
}

#[derive(Debug)]
#[derive(Copy, Clone)]
enum Hittable {
    Ball(usize), // The ball's coll.self_id
    Wall(Wall),
}

impl App {
    /// Create a new app
    fn new(gl: GlGraphics, balls: [Ball<UndefinedCollision>; TOTAL_BALLS]) -> App {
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
            let ball_tuple = (0..TOTAL_BALLS).fold(wall_tuple, |min, b2| {
                let time = ball.hits_ball(&balls[b2]);
                if min.0 > time {
                    (time, Hittable::Ball(b2))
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
                mass: ball.mass,
                color: ball.color,
                coll: Collision {
                    self_id: b,
                    object: ball_tuple.1,
                    time: ball_tuple.0,
                }
            }
        }).collect::<Vec<Ball<Collision>>>().try_into().unwrap();
        App { gl, balls }
    }

    /// Render the app
    fn render(&mut self, args: &RenderArgs) {
        use graphics::*;

        self.gl.draw(args.viewport(), |c, gl| {
            // Clear the screen
            clear(graphics::color::BLACK, gl);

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
    fn update(&mut self, _args: &UpdateArgs) {
        let mut time_left = 1.0;
        let mut loop_threshold = 100; // Just in case of an endless loop

        while loop_threshold > 0 {
            let b: usize = self.balls.iter().fold(0, |m, ball| {
                if ball.coll.time > self.balls[m].coll.time {
                    m
                } else {
                    ball.coll.self_id
                }
            });
            let coll_time = self.balls[b].coll.time;
            if coll_time == 0.0 {
                println!("DOUBLE COLLISION!!!");
            }
            if coll_time > time_left { break }
            for ball in self.balls.iter_mut() {
                ball.roll(coll_time);
            }
            match self.balls[b].coll.object {
                Hittable::Ball(b2) => {
                    println!("Ball #{} hits ball #{}", b, b2);
                    let (b, b2) = (b.min(b2), b.max(b2));
                    // Bounce the balls against each other
                    let (former_b, latter_b) = self.balls.split_at_mut(b + 1);
                    former_b[b].bounce_against_ball(&mut latter_b[b2 - b - 1]);
                    // Find & save the next collision
                    let ver_coll1 = self.balls[b].hits_wall(&Wall::Vertical);
                    let hor_coll1 = self.balls[b].hits_wall(&Wall::Horisontal);
                    self.balls[b].coll.time = ver_coll1.min(hor_coll1);
                    self.balls[b].coll.object = Hittable::Wall(
                        if ver_coll1 < hor_coll1 {
                            Wall::Vertical
                        } else {
                            Wall::Horisontal
                        }
                    );
                    let ver_coll2 = self.balls[b2].hits_wall(&Wall::Vertical);
                    let hor_coll2 = self.balls[b2].hits_wall(&Wall::Horisontal);
                    self.balls[b2].coll.time = ver_coll2.min(hor_coll2);
                    self.balls[b2].coll.object = Hittable::Wall(
                        if ver_coll2 < hor_coll2 {
                            Wall::Vertical
                        } else {
                            Wall::Horisontal
                        }
                    );
                    for b3 in 0..TOTAL_BALLS {
                        let coll13 = self.balls[b].hits_ball(&self.balls[b3]);
                        let coll23 = self.balls[b2].hits_ball(&self.balls[b3]);
                        if self.balls[b3].coll.time > coll13 {
                            self.balls[b3].coll.time = coll13;
                            self.balls[b3].coll.object = Hittable::Ball(b);
                        }
                        if self.balls[b3].coll.time > coll23 {
                            self.balls[b3].coll.time = coll23;
                            self.balls[b3].coll.object = Hittable::Ball(b2);
                        }
                        if self.balls[b].coll.time > coll13 {
                            self.balls[b].coll.time = coll13;
                            self.balls[b].coll.object = Hittable::Ball(b3);
                        }
                        if self.balls[b2].coll.time > coll23 {
                            self.balls[b2].coll.time = coll23;
                            self.balls[b2].coll.object = Hittable::Ball(b3);
                        }
                    }

                },
                Hittable::Wall(wall) => {
                    println!("Ball #{} hits {:?} wall", b, wall);
                    // Bounce the ball against the wall
                    self.balls[b].bounce_against_wall(&wall);
                    // Find & save the next collision
                    let ver_coll = self.balls[b].hits_wall(&Wall::Vertical);
                    let hor_coll = self.balls[b].hits_wall(&Wall::Horisontal);
                    self.balls[b].coll.time = ver_coll.min(hor_coll);
                    self.balls[b].coll.object = Hittable::Wall(
                        if ver_coll < hor_coll {
                            Wall::Vertical
                        } else {
                            Wall::Horisontal
                        }
                    );
                    for b2 in 0..TOTAL_BALLS {
                        let coll = self.balls[b].hits_ball(&self.balls[b2]);
                        if self.balls[b2].coll.time > coll {
                            self.balls[b2].coll.time = coll;
                            self.balls[b2].coll.object = Hittable::Ball(b);
                        }
                        if self.balls[b].coll.time > coll {
                            self.balls[b].coll.time = coll;
                            self.balls[b].coll.object = Hittable::Ball(b2);
                        }
                    }
                },
            }
            time_left -= coll_time;
            loop_threshold -= 1;
        };

        for ball in self.balls.iter_mut() {
            ball.roll(time_left);
        }
    }
}

impl<Tag> Ball<Tag> {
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
                    println!("Ball will hit wall in {} or {}", sol1, sol2);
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
                    println!("Ball will hit wall in {} or {}", sol1, sol2);
                    sol1.max(sol2)
                }
            },
        };
        time
    }

    /// Calculate how much time will it take for to balls to hit each other
    fn hits_ball(&self, other: &Ball<Tag>) -> f32 {
        // Calculate relative ball properties
        let vx = self.vel_x - other.vel_x;
        let vy = self.vel_y - other.vel_y;
        let px = self.pos_x - other.pos_x;
        let py = self.pos_y - other.pos_y;
        let r = self.radius + other.radius;

        // These will be used in the computation
        let a = vx * vx + vy * vy;
        let b = vx * py - vy * px;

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

impl Ball<Collision> {
    /// Move the ball for a given period of time
    fn roll(&mut self, period: f32) {
        self.pos_x = self.pos_x + self.vel_x * period;
        self.pos_y = self.pos_y + self.vel_y * period;
        self.coll.time -= period;
    }

    /// Change the velocity of the ball when it hits a wall
    fn bounce_against_wall(&mut self, wall: &Wall) {
        match wall {
            Wall::Vertical => self.vel_x = -self.vel_x,
            Wall::Horisontal => self.vel_y = -self.vel_y,
        }
    }

    /// Change the velocity of a ball when it hits another ball
    fn bounce_against_ball(&mut self, other: &mut Ball<Collision>) {
        // Short names
        let v1x = self.vel_x;
        let v1y = self.vel_y;
        let v2x = other.vel_x;
        let v2y = other.vel_y;
        let m1 = self.mass;
        let m2 = other.mass;
        // The vector, joining the centers of the 2 balls (base)
        let bx = self.pos_x - other.pos_x;
        let by = self.pos_y - other.pos_y;
        let b_square = bx * bx + by * by;
        // Projections of the balls' velocities on the base vector
        let p1x = (v1x * bx + v1y * by) * bx / b_square;
        let p1y = (v1x * bx + v1y * by) * by / b_square;
        let p2x = (v2x * bx + v2y * by) * bx / b_square;
        let p2y = (v2x * bx + v2y * by) * by / b_square;
        // The tangent speeds
        let t1x = v1x - p1x;
        let t1y = v1y - p1y;
        let t2x = v2x - p2x;
        let t2y = v2y - p2y;
        // Projected speeds after collision
        let pc1x = (p1x * m1 - p1x * m2 + 2.0 * p2x * m2) / (m1 + m2);
        let pc1y = (p1y * m1 - p1y * m2 + 2.0 * p2y * m2) / (m1 + m2);
        let pc2x = (p2x * m2 - p2x * m1 + 2.0 * p1x * m1) / (m1 + m2);
        let pc2y = (p2y * m2 - p2y * m1 + 2.0 * p1y * m1) / (m1 + m2);
        /*
        let pc1x = p2x;
        let pc1y = p2y;
        let pc2x = p1x;
        let pc2y = p1y;
        */
        // Final velocities
        self.vel_x = pc1x + t1x;
        self.vel_y = pc1y + t1y;
        other.vel_x = pc2x + t2x;
        other.vel_y = pc2y + t2y;
    }
}

fn main() {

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
        [
            Ball {
                pos_x: 300.0,
                pos_y: 300.0,
                vel_x: 0.0,
                vel_y: 0.0,
                radius: 50.0,
                mass: 1.0,
                color: graphics::color::RED,
                coll: UndefinedCollision,
            },
            Ball {
                pos_x: 400.0,
                pos_y: 300.0,
                vel_x: 0.0,
                vel_y: 0.0,
                radius: 50.0,
                mass: 1.0,
                color: graphics::color::WHITE,
                coll: UndefinedCollision,
            },
            Ball {
                pos_x: 500.0,
                pos_y: 300.0,
                vel_x: 0.0,
                vel_y: 0.0,
                radius: 50.0,
                mass: 1.0,
                color: graphics::color::YELLOW,
                coll: UndefinedCollision,
            },
            Ball {
                pos_x: 900.0,
                pos_y: 300.0,
                vel_x: -10.0,
                vel_y: 0.0,
                radius: 50.0,
                mass: 1.0,
                color: graphics::color::CYAN,
                coll: UndefinedCollision,
            },
        ],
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
