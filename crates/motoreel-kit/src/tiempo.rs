//! The bullet time's clocks: the scene's time slowing into the freeze and speeding back out of
//! it (a speed ramp), and the soft ease a camera move settles with.
//!
//! **One clock for everything that moves in the scene** (`fisico`): the toys, the graph's pens
//! and the suspended particles all read [`Rampa::escena`], so they slow, stop and restart
//! together. The ramps are on the *speed*, not on the position: the time warp of a film's
//! speed ramp (real time → 0 over the ramp), integrated in closed form.

/// Hermite smoothstep, `3x² − 2x³`, on `x` clamped to [0, 1].
#[must_use]
pub fn paso(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Its integral from 0 to `x` (clamped to [0, 1]): `x³ − x⁴/2`; ½ at 1.
fn integral_paso(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * x - x * x * x * x / 2.0
}

/// Perlin's smootherstep, `6x⁵ − 15x⁴ + 10x³`: zero speed **and** zero acceleration at both
/// ends, so a camera move eases in, travels and settles without a jolt (K. Perlin, «Improving
/// Noise», SIGGRAPH 2002).
#[must_use]
pub fn suave(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * x * (x * (6.0 * x - 15.0) + 10.0)
}

/// A speed ramp into a freeze and back out (s, video time): the scene runs at real speed until
/// `frena`, slows on a smoothstep to a stop at `congela`, stays stopped until `suelta`, and
/// speeds back up on a smoothstep to real speed at `real`.
///
/// Contract: `frena < congela ≤ suelta < real`, all finite (a scene's own constants; its
/// `comprobar` checks them before rendering).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rampa {
    pub frena: f64,
    pub congela: f64,
    pub suelta: f64,
    pub real: f64,
}

impl Rampa {
    /// The scene's speed at video time `t` ∈ [0, 1] (1: real time; 0: frozen).
    #[must_use]
    pub fn velocidad(&self, t: f64) -> f64 {
        if t < self.suelta {
            1.0 - paso((t - self.frena) / (self.congela - self.frena))
        } else {
            paso((t - self.suelta) / (self.real - self.suelta))
        }
    }

    /// The scene's time at video time `t`: the integral of [`Rampa::velocidad`] from 0.
    /// Continuous, never decreasing, constant over the freeze.
    #[must_use]
    pub fn escena(&self, t: f64) -> f64 {
        let r1 = self.congela - self.frena;
        let r2 = self.real - self.suelta;
        let alto = self.frena + r1 / 2.0;
        if t <= self.frena {
            t
        } else if t <= self.suelta {
            let x = (t - self.frena) / r1;
            self.frena + r1 * (x.min(1.0) - integral_paso(x))
        } else {
            alto + r2 * integral_paso((t - self.suelta) / r2) + (t - self.real).max(0.0)
        }
    }

    /// The scene's time when it stops (from `congela` to `suelta`).
    #[must_use]
    pub fn alto(&self) -> f64 {
        self.frena + (self.congela - self.frena) / 2.0
    }

    /// Whether the times are in order (the struct's contract).
    #[must_use]
    pub fn valida(&self) -> bool {
        self.frena < self.congela && self.congela <= self.suelta && self.suelta < self.real
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: Rampa = Rampa {
        frena: 6.8,
        congela: 7.3,
        suelta: 19.9,
        real: 20.4,
    };

    /// Real time before the ramp, stopped at its end, real time again after the way back, and
    /// the scene's time never goes back.
    #[test]
    fn la_rampa_frena_para_y_vuelve() {
        assert!(R.valida());
        assert_eq!(R.escena(3.0), 3.0);
        assert!((R.escena(R.congela) - R.alto()).abs() < 1e-12);
        assert!((R.escena(12.0) - R.alto()).abs() < 1e-12);
        assert!((R.escena(25.0) - (R.alto() + 0.25 + 25.0 - R.real)).abs() < 1e-12);
        let s: Vec<f64> = (0..=3000).map(|i| R.escena(f64::from(i) / 100.0)).collect();
        assert!(s.windows(2).all(|w| w[1] >= w[0]), "monotonic");
    }

    /// The clock is continuous and so is its speed: no jump at any edge of the ramps (a jump
    /// in speed is the jerk a hard cut to slow motion has).
    #[test]
    fn sin_saltos() {
        for t in [R.frena, R.congela, R.suelta, R.real] {
            let (a, b) = (R.escena(t - 1e-7), R.escena(t + 1e-7));
            assert!((a - b).abs() < 1e-6, "clock at {t}");
            let (va, vb) = (R.velocidad(t - 1e-7), R.velocidad(t + 1e-7));
            assert!((va - vb).abs() < 1e-5, "speed at {t}");
        }
        // the clock's slope is the speed
        for t in [6.9, 7.1, 20.0, 20.2] {
            let d = (R.escena(t + 1e-5) - R.escena(t - 1e-5)) / 2e-5;
            assert!(
                (d - R.velocidad(t)).abs() < 1e-6,
                "{t}: {d} vs {}",
                R.velocidad(t)
            );
        }
    }

    /// An invalid ramp is caught by its check, not by a NaN in a frame.
    #[test]
    fn una_rampa_al_reves_no_es_valida() {
        assert!(!Rampa {
            frena: 7.3,
            congela: 6.8,
            suelta: 19.9,
            real: 20.4
        }
        .valida());
        assert!(!Rampa {
            frena: 6.8,
            congela: 7.3,
            suelta: 20.4,
            real: 19.9
        }
        .valida());
    }

    /// The camera's ease: 0 and 1 at the ends with flat speed there, symmetric.
    #[test]
    fn suave_asienta() {
        assert_eq!((suave(0.0), suave(1.0)), (0.0, 1.0));
        assert!((suave(0.5) - 0.5).abs() < 1e-12);
        let v = |x: f64| (suave(x + 1e-6) - suave(x - 1e-6)) / 2e-6;
        assert!(v(1e-3) < 1e-4 && v(1.0 - 1e-3) < 1e-4 && v(0.5) > 1.8);
        assert_eq!(suave(-3.0), 0.0);
    }
}
