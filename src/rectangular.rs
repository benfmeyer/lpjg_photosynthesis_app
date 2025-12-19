pub struct RectangularParams {
    pub alpha: f64,
    pub a_max: f64,
    /// Q10 multiplier (how rate changes per 10°C)
    pub q10: f64,
    /// reference temperature for Q10 scaling (°C)
    pub t_ref: f64,
}

impl Default for RectangularParams {
    fn default() -> Self {
        Self {
            alpha: 0.02,
            a_max: 20.0,
            q10: 1.8,
            t_ref: 20.0,
        }
    }
}

/// Compute a rectangular-hyperbola shaped photosynthesis response, but scaled by a Q10 temperature
/// factor so that the x-axis is temperature (°C) and the y-axis is the photosynthetic rate.
///
/// - `t_min`: starting temperature (°C)
/// - `dx`: temperature step between samples (°C)
/// - `samples`: number of samples (>= 2)
/// - `params`: rectangular model parameters (alpha, a_max, q10, t_ref)
///
/// Returns a Vec of [temperature, rate] pairs ready for plotting.
pub fn compute_curve(t_min: f64, dx: f64, samples: usize, params: &RectangularParams) -> Vec<[f64; 2]> {
    let mut pts = Vec::with_capacity(samples);

    for i in 0..samples {
        let t = t_min + i as f64 * dx;

        // base rectangular hyperbola response using temperature as the "input".
        let base_rate = (params.alpha * t) / (1.0 + (params.alpha * t / params.a_max));

        // Q10 temperature scaling: multiplier = q10 ^ ((T - Tref) / 10)
        let q_mult = params.q10.powf((t - params.t_ref) / 10.0);

        let rate = base_rate * q_mult;

        pts.push([t, rate]);
    }

    pts
}
