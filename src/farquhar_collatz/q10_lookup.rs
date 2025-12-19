pub(super) const Q10_MIN_TEMP: f64 = -70.0;
pub(super) const Q10_MAX_TEMP: f64 = 70.0;
pub(super) const Q10_PRECISION: f64 = 0.01;

pub(super) struct LookupQ10 {
    data: Vec<f64>
}

impl LookupQ10 {
    pub(super) fn new(q10: f64, base25: f64) -> Self {
        let n = (((Q10_MAX_TEMP - Q10_MIN_TEMP) / Q10_PRECISION).round() as usize).saturating_add(1);
        let mut data = Vec::with_capacity(n);
        let mut t = Q10_MIN_TEMP;
        for _ in 0..n {
            let multiplier = q10.powf((t-25.0)/10.0);
            data.push(base25 * multiplier);
            t += Q10_PRECISION;
        }
        Self {data}
    }

    pub(super) fn get(&self, tair: f64) -> f64 {
        let t = tair.clamp(Q10_MIN_TEMP, Q10_MAX_TEMP);
        let idx = ((t - Q10_MIN_TEMP)/Q10_PRECISION).round() as usize;
        let bnd_idx = idx.min(self.data.len()-1);
        self.data[bnd_idx]
    }
}