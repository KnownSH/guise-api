use crate::bindings::guise::api::math;

macro_rules! replace_math {
    ($($symbol:ident($($input:ident),+) -> $number:ty = $host_function:ident;)*) => {
        $(
            #[unsafe(no_mangle)]
            extern "C" fn $symbol($($input: $number),+) -> $number {
                math::$host_function($($input),+)
            }
        )*
    };
}

replace_math! {
    sinf(x) -> f32 = sin_f32;
    cosf(x) -> f32 = cos_f32;
    tanf(x) -> f32 = tan_f32;
    asinf(x) -> f32 = asin_f32;
    acosf(x) -> f32 = acos_f32;
    atan2f(y, x) -> f32 = atan2_f32;
    expf(x) -> f32 = exp_f32;
    logf(x) -> f32 = ln_f32;
    powf(base, exponent) -> f32 = pow_f32;
    sin(x) -> f64 = sin_f64;
    cos(x) -> f64 = cos_f64;
    pow(base, exponent) -> f64 = pow_f64;
}
