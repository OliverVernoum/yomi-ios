use crate::{num, Num};
use fixed_sqrt::FixedSqrt;
use fixed_trigonometry::{atan::atan2, cos, sin};
use gdnative::prelude::*;

#[derive(NativeClass)]
#[inherit(Reference)]
pub struct FixedMath;

#[derive(ToVariant)]
struct TextVec {
    x: String,
    y: String,
}

#[derive(ToVariant)]
struct IntVec {
    x: i32,
    y: i32,
}

fn text(x: Num, y: Num) -> TextVec {
    TextVec { x: x.to_string(), y: y.to_string() }
}

fn length_squared(x: Num, y: Num) -> Num {
    x * x + y * y
}

fn length(x: Num, y: Num) -> Num {
    length_squared(x, y).sqrt()
}

fn normalized(x: Num, y: Num) -> (Num, Num) {
    let length = length(x, y);
    if length == 0 {
        (Num::ZERO, Num::ZERO)
    } else {
        (x / length, y / length)
    }
}

fn lerp(a: Num, b: Num, f: Num) -> Num {
    a * (Num::ONE - f) + b * f
}

fn turn(from: Num, to: Num) -> Num {
    let tau = Num::PI * 2;
    let difference = (to - from) % tau;
    (difference * 2) % tau - difference
}

pub fn round(value: Num) -> i32 {
    value.round().to_num::<i64>() as i32
}

fn floor(value: Num) -> i32 {
    value.floor().to_num::<i64>() as i32
}

#[methods]
impl FixedMath {
    fn new(_owner: &Reference) -> Self {
        Self
    }

    #[method]
    fn add(&self, x: String, y: String) -> String {
        (num(&x) + num(&y)).to_string()
    }
    #[method]
    fn sub(&self, x: String, y: String) -> String {
        (num(&x) - num(&y)).to_string()
    }
    #[method]
    fn mul(&self, x: String, y: String) -> String {
        (num(&x) * num(&y)).to_string()
    }
    #[method]
    fn div(&self, x: String, y: String) -> String {
        (num(&x) / num(&y)).to_string()
    }
    #[method]
    fn eq(&self, x: String, y: String) -> bool {
        num(&x) == num(&y)
    }
    #[method]
    fn gt(&self, x: String, y: String) -> bool {
        num(&x) > num(&y)
    }
    #[method]
    fn ge(&self, x: String, y: String) -> bool {
        num(&x) >= num(&y)
    }
    #[method]
    fn lt(&self, x: String, y: String) -> bool {
        num(&x) < num(&y)
    }
    #[method]
    fn le(&self, x: String, y: String) -> bool {
        num(&x) <= num(&y)
    }
    #[method]
    fn abs(&self, x: String) -> String {
        num(&x).abs().to_string()
    }
    #[method]
    fn sign(&self, x: String) -> i32 {
        num(&x).signum().to_num()
    }
    #[method]
    fn round(&self, value: String) -> i32 {
        round(num(&value))
    }
    #[method]
    fn floor(&self, value: String) -> i32 {
        floor(num(&value))
    }
    #[method]
    fn ceil(&self, value: String) -> i32 {
        num(&value).ceil().to_num::<i64>() as i32
    }
    #[method]
    fn powu(&self, n: String, p: u32) -> String {
        let base = num(&n);
        (0..p).fold(Num::ONE, |total, _| total * base).to_string()
    }
    #[method]
    fn deg2rad(&self, deg: String) -> String {
        (num(&deg) * Num::PI / 180).to_string()
    }

    #[method]
    fn lerp_string(&self, a: String, b: String, f: String) -> String {
        let (a, b, f) = (num(&a), num(&b), num(&f));
        lerp(a, b, f).to_string()
    }
    #[method]
    fn lerp_int(&self, a: String, b: String, max: i32, f: i32) -> i32 {
        let (a, b) = (num(&a), num(&b));
        floor(lerp(a, b, Num::from_num(f) / Num::from_num(max)))
    }
    #[method]
    fn int_map(&self, value: i32, istart: i32, istop: i32, ostart: i32, ostop: i32) -> i32 {
        let part = Num::from_num(value - istart) / Num::from_num(istop - istart);
        floor(Num::from_num(ostart) + Num::from_num(ostop - ostart) * part)
    }
    #[method]
    fn angle_dist(&self, from: String, to: String) -> String {
        turn(num(&from), num(&to)).to_string()
    }
    #[method]
    fn lerp_angle(&self, from: String, to: String, weight: String) -> String {
        let (from, to) = (num(&from), num(&to));
        (from + turn(from, to) * num(&weight)).to_string()
    }

    #[method]
    fn vec_add(&self, x1: String, y1: String, x2: String, y2: String) -> TextVec {
        text(num(&x1) + num(&x2), num(&y1) + num(&y2))
    }
    #[method]
    fn vec_sub(&self, x1: String, y1: String, x2: String, y2: String) -> TextVec {
        text(num(&x1) - num(&x2), num(&y1) - num(&y2))
    }
    #[method]
    fn vec_mul(&self, x: String, y: String, f: String) -> TextVec {
        let f = num(&f);
        text(num(&x) * f, num(&y) * f)
    }
    #[method]
    fn vec_scale(&self, x: String, y: String, f: String) -> IntVec {
        let f = num(&f);
        IntVec { x: round(num(&x) * f), y: round(num(&y) * f) }
    }
    #[method]
    fn vec_div(&self, x: String, y: String, f: String) -> TextVec {
        let f = num(&f);
        text(num(&x) / f, num(&y) / f)
    }
    #[method]
    fn vec_dot(&self, x1: String, y1: String, x2: String, y2: String) -> String {
        (num(&x1) * num(&x2) + num(&y1) * num(&y2)).to_string()
    }
    #[method]
    fn vec_round(&self, x: String, y: String) -> IntVec {
        IntVec { x: round(num(&x)), y: round(num(&y)) }
    }
    #[method]
    fn vec_len(&self, x: String, y: String) -> String {
        length(num(&x), num(&y)).to_string()
    }
    #[method]
    fn vec_len_squared(&self, x: String, y: String) -> String {
        length_squared(num(&x), num(&y)).to_string()
    }
    #[method]
    fn vec_dist(&self, x1: String, y1: String, x2: String, y2: String) -> String {
        length(num(&x2) - num(&x1), num(&y2) - num(&y1)).to_string()
    }
    #[method]
    fn vec_dist_squared(&self, x1: String, y1: String, x2: String, y2: String) -> String {
        length_squared(num(&x2) - num(&x1), num(&y2) - num(&y1)).to_string()
    }
    #[method]
    fn normalized_vec(&self, x: String, y: String) -> TextVec {
        let (x, y) = normalized(num(&x), num(&y));
        text(x, y)
    }
    #[method]
    fn normalized_vec_times(&self, x: String, y: String, f: String) -> TextVec {
        let ((x, y), f) = (normalized(num(&x), num(&y)), num(&f));
        text(x * f, y * f)
    }
    #[method]
    fn rotate_vec(&self, x: String, y: String, angle: String) -> TextVec {
        let (x, y, angle) = (num(&x), num(&y), num(&angle));
        let (sin, cos) = (sin(angle), cos(angle));
        text(x * cos - y * sin, x * sin + y * cos)
    }
    #[method]
    fn angle_to_vec(&self, angle: String) -> TextVec {
        let angle = num(&angle);
        text(cos(angle), sin(angle))
    }
    #[method]
    fn vec_to_angle(&self, x: String, y: String) -> String {
        atan2(num(&y), num(&x)).to_string()
    }
    /// Odd, but what the game's code expects: x and y are swapped in the final step.
    #[method]
    fn get_x_intercept(&self, x1: String, y1: String, x2: String, y2: String) -> String {
        let (x1, y1, x2, y2) = (num(&x1), num(&y1), num(&x2), num(&y2));
        if x2 == x1 {
            return "0".into();
        }
        if y2 == y1 {
            return if x2 > x1 { i32::MAX } else { -i32::MAX }.to_string();
        }
        let slope = (y2 - y1) / (x2 - x1);
        let start = x1 - y1 * slope;
        ((y1 - start) / slope).to_string()
    }
}
