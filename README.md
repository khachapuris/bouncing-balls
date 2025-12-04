# Precise bouncing ball simulation

This project simulates multiple balls bouncing off each other and the screen
edges. It is written in Rust and uses Piston graphics library.

## Specialization

+ Perfectly round & solid balls
+ No inter-ball or air friction
+ No vertical gravity
+ Variable ball radius
+ Variable ball mass
+ Variable ball color

## Distinct features

In contrast to many other similar simulations, this project calculates
the precise place and time of each collision, instead of just moving the
balls until they overlap. This leads to the following features of this
algorithm:

1. Reversibility:
    + Running the simulation backwards returns the initial position

2. Less cases of weird behaviour:
    + No balls flying through each other on high speed
    + No balls "drifting" through the edge of the screen
    + No balls suddenly getting extremely fast from regular positions

3. Simulation efficiency depends on the number of collisions, not balls
    + Tightly packed balls collide at a very high rate, leading to
    worse performance
    + Loose balls make a lot less collisions per time unit,
    bringing time efficiency back up

## Known issues

+ Initially, balls may overlap; this is because the position generator
does not check if balls are over one another or not. After some time, though,
each ball will go its own way and no more overlay will be seen.

## Usage

Adjust the static variables and/or the array with balls defined in the main
function. Enjoy!
