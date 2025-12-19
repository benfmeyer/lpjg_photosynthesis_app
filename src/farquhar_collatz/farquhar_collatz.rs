use std::f32::MAX;

use super::q10_lookup::LookupQ10;


const PATMOS: f64 = 1.0e5;
const PO2: f64 = 2.09e4;
const CO2_CONV: f64 = 1.0e-6;
const ALPHA_C3: f64 = 0.08;
const BC3: f64 = 0.015;
const THETA: f64 = 0.7;
const CATMASS: f64 = 12.0;
const CQ: f64 = 4.6e-6;


#[derive(Clone, Copy, Debug)]
pub struct FarquharParams {
    pub co2: f64,
    pub fpar: f64,
    pub par: f64,
    pub alphaa: f64,
    pub pstair_min: f64,
    pub pstair_low: f64,
    pub pstair_max: f64,
    pub pstair_high: f64,
    pub lambda: f64,
    pub daylength: f64

}

impl Default for FarquharParams {
    fn default() -> Self {
        Self {
            co2: 420.0,
            fpar: 1.0,
            par: 4000000.0,
            alphaa: 0.6,
            pstair_min: -2.0,
            pstair_low: 15.0,
            pstair_max: 38.0,
            pstair_high: 25.0,
            lambda: 0.8,
            daylength: 10.0,
        }
    }
}

fn calc_vmax(
    daylength: f64,
    c1: f64,
    c2: f64,
    tscalar: f64,
    apar: f64,
) -> f64 {
    
    let s = 24.0 / daylength * BC3;
    let sigma = f64::max(0.0, 1.0 - (c2 - s) / (c2 - THETA * s)).sqrt();
    let vmax = 1.0 / BC3 * CATMASS * CQ * c1 / c2 * tscalar * apar * 
        (2.0 * THETA * s * (1.0 - sigma) - s + c2 * sigma);
    
    return vmax;
}

pub fn compute_curve(
    x_min: f64,
    dx: f64,
    samples: usize,
    params: &FarquharParams,
) -> Vec<[f64;2]> {
    
    let mut pts = Vec::with_capacity(samples);

    let lookup_tau = LookupQ10::new(0.57, 2600.0);
    let lookup_kc = LookupQ10::new(2.1, 30.0);
    let lookup_ko = LookupQ10::new(1.2, 3.0e4);

    let apar = params.par * params.fpar * params.alphaa;

    let k1 = (params.pstair_min + params.pstair_low) / 2.0;
    
    for i in 0..samples {
        let tair = x_min + dx * (i as f64); 
        
        let tair_tau = lookup_tau.get(tair);
        let tair_kc = lookup_kc.get(tair);
        let tair_ko = lookup_ko.get(tair);

        let tscalar = (
            1.0 - 0.01*(4.6/(params.pstair_max-params.pstair_high)*(tair-params.pstair_high)).exp()
        )/(
            1.0+((k1-tair)/(k1-params.pstair_min)*4.6).exp()
        );

        let gammastar = PO2 / 2.0 / tair_tau;
        let pi_co2 = params.lambda * params.co2 * PATMOS * CO2_CONV;
        
        let c2 = (pi_co2 - gammastar) / (pi_co2 + tair_kc * (1.0 + PO2 / tair_ko));
        let c1 = (pi_co2 - gammastar) / (pi_co2 + 2.0 * gammastar) * ALPHA_C3;
        dbg!(c2, pi_co2, gammastar);
        let vmax = calc_vmax(params.daylength, c1, c2, tscalar, apar);

        let _rd_g = vmax * BC3;
        let je = c1 * tscalar * apar * CATMASS * CQ / params.daylength;
        let jc = c2 * vmax / 24.0;

        let adg_g = (je + jc - ((je + jc) * (je + jc) - 4.0 * THETA * je * jc).sqrt()) / 
            (2.0 * THETA) * params.daylength;

        pts.push([tair, adg_g]);
        

    }
    pts
}