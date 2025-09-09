use std::env;

const SOC_LUT: &[(f32, u8)] = &[
    (1.60, 100),
    (1.50, 90),
    (1.45, 80),
    (1.35, 60),
    (1.30, 50),
    (1.25, 40),
    (1.20, 30),
    (1.15, 20),
    (1.10, 10),
    (1.00, 0),
];
const N_SERIES: f32 = 4.0;
const LOAD_OFFSET_PER_CELL: f32 = 0.07;

fn soc_from_cell_v(v_cell: f32) -> u8 {
    if v_cell >= SOC_LUT[0].0 {
        return 100;
    }
    if v_cell <= SOC_LUT[SOC_LUT.len() - 1].0 {
        return 0;
    }
    for i in 0..(SOC_LUT.len() - 1) {
        let (v_hi, p_hi) = SOC_LUT[i];
        let (v_lo, p_lo) = SOC_LUT[i + 1];
        if v_cell <= v_hi && v_cell >= v_lo {
            let t = (v_cell - v_lo) / (v_hi - v_lo);
            let p = (p_lo as f32) + t * ((p_hi as f32) - (p_lo as f32));
            return libm::roundf(p).clamp(0.0, 100.0) as u8;
        }
    }
    0
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        println!("Use: program <voltage>");
    }
    let v_bat = &args[1].parse::<f32>().unwrap();
    let mut v_cell = v_bat / N_SERIES;
    v_cell += LOAD_OFFSET_PER_CELL;
    let soc = soc_from_cell_v(v_cell);
    println!(
        "V_bat={:.3} V | V_cell*={:.3} V | SoC={}%",
        v_bat, v_cell, soc
    );
}
