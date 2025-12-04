//! This crate contains a bouncing ball simulation

extern crate glutin_window;
extern crate graphics;
extern crate opengl_graphics;
extern crate piston;
extern crate rand;

use glutin_window::GlutinWindow as Window;
use opengl_graphics::{GlGraphics, OpenGL};
use piston::event_loop::{EventSettings, Events};
use piston::input::{RenderArgs, RenderEvent, UpdateArgs, UpdateEvent};
use piston::window::WindowSettings;
use rand::prelude::*;

use std::f32;

// Global variables
static SCR_WIDTH: u32 = 1920;
static SCR_HEIGHT: u32 = 1046;
static TOTAL_BALLS: usize = 300;
static LOOP_THRESHOLD: usize = 300;

/// Store the simulation state
struct App {
    gl: GlGraphics,
    balls: [Ball<Collision>; TOTAL_BALLS],
}

/// Collision for balls before entering the simulation
#[derive(Debug)]
struct UndefinedCollision;

/// A ball's next collision
#[derive(Debug)]
struct Collision {
    self_id: usize,
    object: Hittable,
    time: f32,
}

/// A single ball
#[derive(Debug)]
struct Ball<Tag> {
    pos_x: f32,
    pos_y: f32,
    vel_x: f32,
    vel_y: f32,
    radius: f32,
    mass: f32,
    color: [f32; 4] /* R,G,B & A respectively */,
    coll: Tag,
}

/// A wall on the screen boundaries
#[derive(Debug)]
#[derive(Copy, Clone)]
enum Wall {
    /// Right or left wall
    Vertical,
    /// Top or bottom wall
    Horisontal,
}

/// Either a ball or a wall
#[derive(Debug)]
#[derive(Copy, Clone)]
enum Hittable {
    Ball(usize /* the ball's coll.self_id */),
    Wall(Wall),
}

impl App {
    /// Create a new app
    fn new(gl: GlGraphics, balls: [Ball<UndefinedCollision>; TOTAL_BALLS]) -> App {
        let balls = (0..TOTAL_BALLS).map(|b| {
            let ball = &balls[b];
            let wall_tuple = ball.hits_closest_wall();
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
        let mut loop_threshold = LOOP_THRESHOLD; // Manage extreme performance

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
                eprintln!("A double collision occurred. It may be handled incorrectly.");
            }
            if coll_time > time_left { break }
            for ball in self.balls.iter_mut() {
                ball.roll(coll_time);
            }
            match self.balls[b].coll.object {
                Hittable::Ball(b2) => {
                    let b1 = b;
                    // Bounce the balls against each other
                    let (b1, b2) = (b1.min(b2), b.max(b2));
                    let (vec1, vec2) = self.balls.split_at_mut(b1 + 1);
                    vec1[b1].bounce_against_ball(&mut vec2[b2 - b1 - 1]);
                    // Find & save the next collision
                    let wall_tuple1 = self.balls[b1].hits_closest_wall();
                    let mut ball1_time = wall_tuple1.0;
                    let mut ball1_object = wall_tuple1.1;
                    let wall_tuple2 = self.balls[b2].hits_closest_wall();
                    let mut ball2_time = wall_tuple2.0;
                    let mut ball2_object = wall_tuple2.1;
                    for b3 in 0..TOTAL_BALLS {
                        let coll13 = self.balls[b1].hits_ball(&self.balls[b3]);
                        let coll23 = self.balls[b2].hits_ball(&self.balls[b3]);
                        let mut hits_bouncing_ball = true;
                        // Update balls that were supposed to hit colliding balls
                        if let Hittable::Ball(k) = self.balls[b3].coll.object {
                            if k == b1 || k == b2 {
                                hits_bouncing_ball = true;
                                let wall_tuple3 = self.balls[b3].hits_closest_wall();
                                self.balls[b3].coll.time = wall_tuple3.0;
                                self.balls[b3].coll.object = wall_tuple3.1;
                                for b4 in 0..TOTAL_BALLS {
                                    let coll = self.balls[b3].hits_ball(&self.balls[b4]);
                                    if self.balls[b3].coll.time > coll {
                                        self.balls[b3].coll.time = coll;
                                        self.balls[b3].coll.object = Hittable::Ball(b4);
                                    }
                                }
                            }
                        }
                        // Update other balls
                        if !hits_bouncing_ball {
                            if self.balls[b3].coll.time > coll13 {
                                self.balls[b3].coll.time = coll13;
                                self.balls[b3].coll.object = Hittable::Ball(b1);
                            }
                            if self.balls[b3].coll.time > coll23 {
                                self.balls[b3].coll.time = coll23;
                                self.balls[b3].coll.object = Hittable::Ball(b2);
                            }
                        }
                        // Find the first collision of the colliding balls
                        if ball1_time > coll13 {
                            ball1_time = coll13;
                            ball1_object = Hittable::Ball(b3);
                        }
                        if ball2_time > coll23 {
                            ball2_time = coll23;
                            ball2_object = Hittable::Ball(b3);
                        }
                    }
                    // Update the balls with the values found
                    self.balls[b1].coll.time = ball1_time;
                    self.balls[b2].coll.time = ball2_time;
                    self.balls[b1].coll.object = ball1_object;
                    self.balls[b2].coll.object = ball2_object;

                },
                Hittable::Wall(wall) => {
                    // Bounce the ball against the wall
                    self.balls[b].bounce_against_wall(&wall);
                    // Find & save the next collision
                    let wall_tuple = self.balls[b].hits_closest_wall();
                    self.balls[b].coll.time = wall_tuple.0;
                    self.balls[b].coll.object = wall_tuple.1;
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
        if loop_threshold <= 0 { panic!(
            "The simulation has become too inefficient to proceed.
This may be caused by drastic mass differences between balls or by the total
amount of balls not fitting into the screen together. To allow higher
collision rates, change the LOOP_THRESHOLD static variable.
"
        ) }
        // Roll each ball to their final position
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
                    f32::INFINITY // Parallel to the wall
                } else {
                    let sol1 = (SCR_WIDTH as f32 - (pos_x + radius)) / vel_x;
                    let sol2 = (radius - pos_x) / vel_x;
                    sol1.max(sol2) // The positive solution
                }
            },
            Wall::Horisontal => {
                if vel_y == 0.0 {
                    f32::INFINITY // Parallel to the wall
                } else {
                    let sol1 = (SCR_HEIGHT as f32 - (pos_y + radius)) / vel_y;
                    let sol2 = (radius - pos_y) / vel_y;
                    sol1.max(sol2) // The positive solution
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

        // Formula for finding the collision time (t):
        //                         ____
        //     -(px vx + py vy) - V D1'
        // t = ------------------------
        //            vx^2 + vy^2
        //
        // D1 = (vx^2 + vy^2) r^2 - (vx py - vy px)^2

        let a = vx * vx + vy * vy;
        let b = vx * py - vy * px;

        // Half the discriminant
        let discriminant1 = a * r * r - b * b;

        // Finally, the answer
        if discriminant1 >= 0.0 {
            let sol = (-(vx * px + vy * py) - discriminant1.sqrt()) / a;
            if sol >= 0.0 {
                sol
            } else {
                f32::INFINITY // Moving in opposite directions
            }
        } else {
            f32::INFINITY // Never touching each other
        }
    }

    /// Calculate which wall does the ball hit first; return the wall & time
    fn hits_closest_wall(&self) -> (f32, Hittable) {
        let ver_coll = self.hits_wall(&Wall::Vertical);
        let hor_coll = self.hits_wall(&Wall::Horisontal);
        if hor_coll > ver_coll {
            (ver_coll, Hittable::Wall(Wall::Vertical))
        } else {
            (hor_coll, Hittable::Wall(Wall::Horisontal))
        }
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

        // Formula for velocity after a hard collision:
        //
        //       v1 (m1 - m2) + 2 v2 m2
        // v1' = -----------------------
        //               m1 + m2

        // Projected speeds after collision
        let pc1x = (p1x * (m1 - m2) + 2.0 * p2x * m2) / (m1 + m2);
        let pc1y = (p1y * (m1 - m2) + 2.0 * p2y * m2) / (m1 + m2);
        let pc2x = (p2x * (m2 - m1) + 2.0 * p1x * m1) / (m1 + m2);
        let pc2y = (p2y * (m2 - m1) + 2.0 * p1y * m1) / (m1 + m2);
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

    // Initialize all balls
    let mut rng = rand::rng();
    let balls = (0..TOTAL_BALLS).map(|i| {
        let max_speed = 1.0;
        if i < TOTAL_BALLS / 2 {
            // Here is how one half of the balls should look
            Ball {
                pos_x: rng.random_range(0.0..(SCR_WIDTH as f32 / 2.0)),
                pos_y: rng.random_range(20.0..(SCR_HEIGHT as f32 - 20.0)),
                vel_x: rng.random_range(-max_speed..max_speed),
                vel_y: rng.random_range(-max_speed..max_speed),
                radius: 25.0,
                mass: 1.0,
                color: [
                    1.0,
                    rng.random_range(0.0..1.0),
                    rng.random_range(0.0..0.5),
                    0.5,
                ],
                coll: UndefinedCollision,
            }
        } else {
            // And this is how the other half of the balls should look
            Ball {
                pos_x: rng.random_range((SCR_WIDTH as f32 / 2.0)..(SCR_WIDTH as f32 - 20.0)),
                pos_y: rng.random_range(20.0..(SCR_HEIGHT as f32 - 20.0)),
                vel_x: rng.random_range(-max_speed..max_speed),
                vel_y: rng.random_range(-max_speed..max_speed),
                radius: 25.0,
                mass: 1.0,
                color: [
                    rng.random_range(0.0..0.5),
                    rng.random_range(0.0..1.0),
                    1.0,
                    0.5,
                ],
                coll: UndefinedCollision,
            }
        }
    }).collect::<Vec<Ball<UndefinedCollision>>>().try_into().unwrap();

    // Create a new game and run it.
    let mut app = App::new (
        GlGraphics::new(opengl),
        balls,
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
