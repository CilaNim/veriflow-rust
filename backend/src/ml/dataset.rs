use super::features::FEATURE_COUNT;

#[derive(Clone, Debug)]
pub struct LabeledSample {
    pub features: [f64; FEATURE_COUNT],
    pub label: u8,
}

/// Deterministic SplitMix64 + Xorshift64-style PRNG requiring no external dependencies.
#[derive(Clone, Debug)]
pub struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    pub fn next_range_usize(&mut self, min: usize, max_inclusive: usize) -> usize {
        if max_inclusive <= min {
            return min;
        }
        let span = (max_inclusive - min + 1) as u64;
        min + (self.next_u64() % span) as usize
    }

    pub fn next_range_f64(&mut self, min: f64, max: f64) -> f64 {
        min + self.next_f64() * (max - min)
    }

    pub fn bernoulli(&mut self, prob: f64) -> bool {
        self.next_f64() < prob
    }
}

pub fn generate_dataset(seed: u64, count: usize) -> Vec<LabeledSample> {
    let mut rng = DeterministicRng::new(seed);
    let mut samples = Vec::with_capacity(count);

    for _ in 0..count {
        let is_fraud = rng.bernoulli(0.28);
        let features = if is_fraud {
            generate_fraud_features(&mut rng)
        } else {
            generate_legit_features(&mut rng)
        };

        samples.push(LabeledSample {
            features,
            label: u8::from(is_fraud),
        });
    }

    samples
}

pub fn generate_buyer_dataset(seed: u64, count: usize) -> Vec<LabeledSample> {
    let mut rng = DeterministicRng::new(seed);
    let mut samples = Vec::with_capacity(count);

    for _ in 0..count {
        let is_scam = rng.bernoulli(0.30);
        let features = if is_scam {
            generate_buyer_scam_features(&mut rng)
        } else {
            generate_buyer_safe_features(&mut rng)
        };

        samples.push(LabeledSample {
            features,
            label: u8::from(is_scam),
        });
    }

    samples
}

fn generate_legit_features(rng: &mut DeterministicRng) -> [f64; FEATURE_COUNT] {
    let amount_usd = if rng.bernoulli(0.06) {
        rng.next_range_f64(450.0, 2100.0)
    } else if rng.bernoulli(0.30) {
        rng.next_range_f64(120.0, 440.0)
    } else {
        rng.next_range_f64(8.0, 140.0)
    };

    let geo_mismatch = if rng.bernoulli(0.06) { 1.0 } else { 0.0 };
    let is_new_device = if rng.bernoulli(0.12) { 1.0 } else { 0.0 };

    let account_age_days = if rng.bernoulli(0.08) {
        rng.next_range_usize(1, 25) as f64
    } else {
        rng.next_range_usize(30, 1500) as f64
    };

    let is_night_hour = if rng.bernoulli(0.10) { 1.0 } else { 0.0 };
    let high_risk_cat = if rng.bernoulli(0.18) { 1.0 } else { 0.0 };

    let velocity_roll = rng.next_f64();
    let velocity_10m = if velocity_roll < 0.78 {
        0.0
    } else if velocity_roll < 0.96 {
        1.0
    } else {
        2.0
    };

    let disposable_email = if rng.bernoulli(0.015) { 1.0 } else { 0.0 };

    [
        (amount_usd * 100.0).round() / 100.0,
        geo_mismatch,
        is_new_device,
        account_age_days,
        is_night_hour,
        high_risk_cat,
        velocity_10m,
        disposable_email,
    ]
}

fn generate_fraud_features(rng: &mut DeterministicRng) -> [f64; FEATURE_COUNT] {
    let typology = rng.next_f64();

    if typology < 0.35 {
        let amount_usd = rng.next_range_f64(12.0, 240.0);
        let geo_mismatch = if rng.bernoulli(0.58) { 1.0 } else { 0.0 };
        let is_new_device = if rng.bernoulli(0.76) { 1.0 } else { 0.0 };
        let account_age_days = if rng.bernoulli(0.65) {
            rng.next_range_usize(0, 14) as f64
        } else {
            rng.next_range_usize(15, 240) as f64
        };
        let is_night_hour = if rng.bernoulli(0.45) { 1.0 } else { 0.0 };
        let high_risk_cat = if rng.bernoulli(0.48) { 1.0 } else { 0.0 };
        let velocity_10m = rng.next_range_usize(2, 7) as f64;
        let disposable_email = if rng.bernoulli(0.52) { 1.0 } else { 0.0 };

        [
            (amount_usd * 100.0).round() / 100.0,
            geo_mismatch,
            is_new_device,
            account_age_days,
            is_night_hour,
            high_risk_cat,
            velocity_10m,
            disposable_email,
        ]
    } else if typology < 0.70 {
        let amount_usd = rng.next_range_f64(420.0, 3600.0);
        let geo_mismatch = if rng.bernoulli(0.80) { 1.0 } else { 0.0 };
        let is_new_device = if rng.bernoulli(0.84) { 1.0 } else { 0.0 };
        let account_age_days = rng.next_range_usize(10, 800) as f64;
        let is_night_hour = if rng.bernoulli(0.56) { 1.0 } else { 0.0 };
        let high_risk_cat = if rng.bernoulli(0.66) { 1.0 } else { 0.0 };
        let velocity_10m = rng.next_range_usize(1, 3) as f64;
        let disposable_email = if rng.bernoulli(0.16) { 1.0 } else { 0.0 };

        [
            (amount_usd * 100.0).round() / 100.0,
            geo_mismatch,
            is_new_device,
            account_age_days,
            is_night_hour,
            high_risk_cat,
            velocity_10m,
            disposable_email,
        ]
    } else {
        let amount_usd = rng.next_range_f64(280.0, 2900.0);
        let geo_mismatch = if rng.bernoulli(0.52) { 1.0 } else { 0.0 };
        let is_new_device = if rng.bernoulli(0.66) { 1.0 } else { 0.0 };
        let account_age_days = rng.next_range_usize(0, 10) as f64;
        let is_night_hour = if rng.bernoulli(0.42) { 1.0 } else { 0.0 };
        let high_risk_cat = if rng.bernoulli(0.86) { 1.0 } else { 0.0 };
        let velocity_10m = rng.next_range_usize(1, 4) as f64;
        let disposable_email = if rng.bernoulli(0.72) { 1.0 } else { 0.0 };

        [
            (amount_usd * 100.0).round() / 100.0,
            geo_mismatch,
            is_new_device,
            account_age_days,
            is_night_hour,
            high_risk_cat,
            velocity_10m,
            disposable_email,
        ]
    }
}

fn generate_buyer_safe_features(rng: &mut DeterministicRng) -> [f64; FEATURE_COUNT] {
    let discount_percent = if rng.bernoulli(0.10) {
        rng.next_range_f64(20.0, 35.0)
    } else {
        rng.next_range_f64(0.0, 18.0)
    };
    let account_age_days = if rng.bernoulli(0.08) {
        rng.next_range_usize(18, 60) as f64
    } else {
        rng.next_range_usize(90, 1500) as f64
    };
    let review_count = if rng.bernoulli(0.10) {
        rng.next_range_usize(4, 15) as f64
    } else {
        rng.next_range_usize(18, 480) as f64
    };
    let rating = if rng.bernoulli(0.08) {
        rng.next_range_f64(3.6, 4.1)
    } else {
        rng.next_range_f64(4.2, 5.0)
    };
    let requires_full_prepayment = if rng.bernoulli(0.22) { 1.0 } else { 0.0 };
    let refuses_pickup = if rng.bernoulli(0.12) { 1.0 } else { 0.0 };
    let community_complaints = if rng.bernoulli(0.02) { 1.0 } else { 0.0 };
    let suspicious_signals = if rng.bernoulli(0.04) { 1.0 } else { 0.0 };

    [
        (discount_percent * 10.0).round() / 10.0,
        account_age_days,
        review_count,
        (rating * 10.0).round() / 10.0,
        requires_full_prepayment,
        refuses_pickup,
        community_complaints,
        suspicious_signals,
    ]
}

fn generate_buyer_scam_features(rng: &mut DeterministicRng) -> [f64; FEATURE_COUNT] {
    let typology = rng.next_f64();

    if typology < 0.40 {
        // Phishing / clone storefront with deep bait discount
        let discount_percent = rng.next_range_f64(45.0, 82.0);
        let account_age_days = rng.next_range_usize(1, 26) as f64;
        let review_count = rng.next_range_usize(0, 6) as f64;
        let rating = if review_count == 0.0 {
            0.0
        } else {
            rng.next_range_f64(1.5, 3.5)
        };
        let requires_full_prepayment = if rng.bernoulli(0.90) { 1.0 } else { 0.0 };
        let refuses_pickup = if rng.bernoulli(0.86) { 1.0 } else { 0.0 };
        let community_complaints = rng.next_range_usize(0, 4) as f64;
        let suspicious_signals = if rng.bernoulli(0.82) { 1.0 } else { 0.0 };

        [
            (discount_percent * 10.0).round() / 10.0,
            account_age_days,
            review_count,
            (rating * 10.0).round() / 10.0,
            requires_full_prepayment,
            refuses_pickup,
            community_complaints,
            suspicious_signals,
        ]
    } else if typology < 0.75 {
        // Social commerce card-transfer prepayment scam
        let discount_percent = rng.next_range_f64(25.0, 62.0);
        let account_age_days = rng.next_range_usize(2, 42) as f64;
        let review_count = rng.next_range_usize(0, 10) as f64;
        let rating = rng.next_range_f64(1.4, 3.6);
        let requires_full_prepayment = if rng.bernoulli(0.95) { 1.0 } else { 0.0 };
        let refuses_pickup = if rng.bernoulli(0.92) { 1.0 } else { 0.0 };
        let community_complaints = rng.next_range_usize(1, 5) as f64;
        let suspicious_signals = if rng.bernoulli(0.68) { 1.0 } else { 0.0 };

        [
            (discount_percent * 10.0).round() / 10.0,
            account_age_days,
            review_count,
            (rating * 10.0).round() / 10.0,
            requires_full_prepayment,
            refuses_pickup,
            community_complaints,
            suspicious_signals,
        ]
    } else {
        // Repeat-offender seller with accumulated community reports
        let discount_percent = rng.next_range_f64(30.0, 72.0);
        let account_age_days = rng.next_range_usize(12, 180) as f64;
        let review_count = rng.next_range_usize(2, 24) as f64;
        let rating = rng.next_range_f64(1.8, 3.4);
        let requires_full_prepayment = if rng.bernoulli(0.80) { 1.0 } else { 0.0 };
        let refuses_pickup = if rng.bernoulli(0.72) { 1.0 } else { 0.0 };
        let community_complaints = rng.next_range_usize(2, 7) as f64;
        let suspicious_signals = if rng.bernoulli(0.55) { 1.0 } else { 0.0 };

        [
            (discount_percent * 10.0).round() / 10.0,
            account_age_days,
            review_count,
            (rating * 10.0).round() / 10.0,
            requires_full_prepayment,
            refuses_pickup,
            community_complaints,
            suspicious_signals,
        ]
    }
}
