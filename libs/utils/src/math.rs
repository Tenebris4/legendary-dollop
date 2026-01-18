use fastnum::UD256;

pub fn abs(lhs: UD256, rhs: UD256) -> UD256 {
    if lhs >= rhs {
        lhs - rhs
    } else {
        rhs - lhs
    }
}