// port of: Arc-160.8/arc-core/src/arc/math/geom/Bresenham2.java

//! Returns a list of points at integer coordinates for a line on a 2D grid, using the Bresenham algorithm.
//!
//! Java recycles `Point2` objects through a `Pool`; `Point2` is a `Copy` value here, so the
//! pool parameters are dropped and the points are pushed by value.

use super::point2::Point2;
use crate::struct_::seq::Seq;

#[derive(Default)]
pub struct Bresenham2 {
    points: Seq<Point2>,
}

impl Bresenham2 {
    pub fn new() -> Self {
        Bresenham2 { points: Seq::new() }
    }

    /// `line(int startX, int startY, int endX, int endY, Intc2 consumer)`: calls `consumer` for each point.
    pub fn line_each(mut start_x: i32, mut start_y: i32, end_x: i32, end_y: i32, mut consumer: impl FnMut(i32, i32)) {
        let dx = (end_x - start_x).abs();
        let dy = (end_y - start_y).abs();
        let sx = if start_x < end_x { 1 } else { -1 };
        let sy = if start_y < end_y { 1 } else { -1 };
        let mut err = dx - dy;
        loop {
            consumer(start_x, start_y);
            if start_x == end_x && start_y == end_y {
                break;
            }
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                start_x += sx;
            }
            if e2 < dx {
                err += dx;
                start_y += sy;
            }
        }
    }

    /// `line(Point2 start, Point2 end)`
    pub fn line_points(&mut self, start: &Point2, end: &Point2) -> &Seq<Point2> {
        self.line(start.x, start.y, end.x, end.y)
    }

    /// The points of the line; the returned list is reused by the next call.
    pub fn line(&mut self, start_x: i32, start_y: i32, end_x: i32, end_y: i32) -> &Seq<Point2> {
        self.points.clear();
        Self::line_into(start_x, start_y, end_x, end_y, &mut self.points);
        &self.points
    }

    /// `line(int startX, int startY, int endX, int endY, Pool<Point2> pool, Seq<Point2> output)`
    pub fn line_into(mut start_x: i32, mut start_y: i32, end_x: i32, end_y: i32, output: &mut Seq<Point2>) -> &mut Seq<Point2> {
        let w = end_x - start_x;
        let h = end_y - start_y;
        let (mut dx1, mut dy1, mut dx2, mut dy2) = (0, 0, 0, 0);
        if w < 0 {
            dx1 = -1;
            dx2 = -1;
        } else if w > 0 {
            dx1 = 1;
            dx2 = 1;
        }
        if h < 0 {
            dy1 = -1;
        } else if h > 0 {
            dy1 = 1;
        }
        let mut longest = w.abs();
        let mut shortest = h.abs();
        if longest <= shortest {
            longest = h.abs();
            shortest = w.abs();
            if h < 0 {
                dy2 = -1;
            } else if h > 0 {
                dy2 = 1;
            }
            dx2 = 0;
        }
        let mut numerator = longest >> 1;
        for _ in 0..=longest {
            output.add(Point2::new(start_x, start_y));
            numerator += shortest;
            if numerator > longest {
                numerator -= longest;
                start_x += dx1;
                start_y += dy1;
            } else {
                start_x += dx2;
                start_y += dy2;
            }
        }
        output
    }

    /// Like `line_into`, but only with horizontal and vertical steps.
    pub fn line_no_diagonal(mut start_x: i32, mut start_y: i32, end_x: i32, end_y: i32, output: &mut Seq<Point2>) -> &mut Seq<Point2> {
        let x_dist = (end_x - start_x).abs();
        let y_dist = -(end_y - start_y).abs();
        let x_step = if start_x < end_x { 1 } else { -1 };
        let y_step = if start_y < end_y { 1 } else { -1 };
        let mut error = x_dist + y_dist;
        output.add(Point2::new(start_x, start_y));
        while start_x != end_x || start_y != end_y {
            if 2 * error - y_dist > x_dist - 2 * error {
                error += y_dist;
                start_x += x_step;
            } else {
                error += x_dist;
                start_y += y_step;
            }
            output.add(Point2::new(start_x, start_y));
        }
        output
    }
}
