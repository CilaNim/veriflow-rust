use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct ReviewSample {
    pub text: String,
    pub rating: Option<f64>,
    pub date_day: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ReviewAnalysis {
    pub negative_hits: u32,
    pub fake_burst_suspected: bool,
    pub snippets: Vec<String>,
    pub summary_ru: String,
    pub summary_en: String,
}

const SCAM_REVIEW_KEYWORDS: &[&str] = &[
    "мошенник",
    "подделк",
    "фейк",
    "обман",
    "кинул",
    "не прислали",
    "не пришёл",
    "не пришел",
    "деньги не вернули",
    "пустая коробка",
    "развод",
    "scam",
    "fake",
    "counterfeit",
    "never arrived",
];

pub fn analyze_reviews(samples: &[ReviewSample]) -> ReviewAnalysis {
    if samples.is_empty() {
        return ReviewAnalysis::default();
    }

    let mut negative_hits = 0u32;
    let mut day_counts: HashMap<String, usize> = HashMap::new();
    let mut short_five_star = 0usize;
    let mut dated_total = 0usize;

    let mut neg_snippets = Vec::new();
    let mut other_snippets = Vec::new();

    for sample in samples {
        let trimmed = sample.text.trim();
        let lower = trimmed.to_lowercase();
        let is_scam_hit = !lower.is_empty() && SCAM_REVIEW_KEYWORDS.iter().any(|kw| lower.contains(kw));

        if is_scam_hit {
            negative_hits += 1;
        }

        if let Some(ref day) = sample.date_day {
            let clean_day = day.trim();
            if !clean_day.is_empty() {
                dated_total += 1;
                *day_counts.entry(clean_day.to_string()).or_insert(0) += 1;
            }
        }

        let is_five = sample.rating.map(|r| r >= 4.9).unwrap_or(false);
        if is_five && trimmed.chars().count() <= 45 {
            short_five_star += 1;
        }

        if !trimmed.is_empty() {
            let short_txt: String = trimmed.chars().take(160).collect();
            let formatted = match sample.rating {
                Some(r) => format!("[{:.0}★] {}", r.round(), short_txt),
                None => short_txt,
            };
            if is_scam_hit {
                if neg_snippets.len() < 5 {
                    neg_snippets.push(formatted);
                }
            } else if other_snippets.len() < 5 {
                other_snippets.push(formatted);
            }
        }
    }

    let max_same_day = day_counts.values().copied().max().unwrap_or(0);
    let same_day_ratio = if dated_total > 0 {
        max_same_day as f64 / dated_total as f64
    } else {
        0.0
    };
    let short_five_ratio = short_five_star as f64 / samples.len() as f64;
    let fake_burst_suspected =
        samples.len() >= 6 && same_day_ratio >= 0.70 && short_five_ratio >= 0.80;

    let mut snippets = neg_snippets;
    for s in other_snippets {
        if snippets.len() >= 5 {
            break;
        }
        snippets.push(s);
    }

    let summary_ru = if negative_hits > 0 && fake_burst_suspected {
        format!(
            "Изучено {} отзывов: найдено {} жалоб на подделку/обман и признаки массовой накрутки 5★ в один день.",
            samples.len(),
            negative_hits
        )
    } else if negative_hits > 0 {
        format!(
            "Изучено {} отзывов: обнаружено {} упоминаний обмана, подделки или недоставки.",
            samples.len(),
            negative_hits
        )
    } else if fake_burst_suspected {
        format!(
            "Изучено {} отзывов: подозрение на накрутку (большинство 5★ короткие и оставлены в один день).",
            samples.len()
        )
    } else {
        format!(
            "Изучено {} последних отзывов: жалоб на мошенничество и аномальной накрутки не выявлено.",
            samples.len()
        )
    };

    let summary_en = if negative_hits > 0 && fake_burst_suspected {
        format!(
            "Analyzed {} reviews: found {} scam/counterfeit mentions and same-day 5★ burst signals.",
            samples.len(),
            negative_hits
        )
    } else if negative_hits > 0 {
        format!(
            "Analyzed {} reviews: detected {} mentions of scam, counterfeit, or non-delivery.",
            samples.len(),
            negative_hits
        )
    } else if fake_burst_suspected {
        format!(
            "Analyzed {} reviews: suspected fake-review burst (short 5★ reviews posted on the same day).",
            samples.len()
        )
    } else {
        format!(
            "Analyzed {} recent reviews: no scam mentions or fake-review burst detected.",
            samples.len()
        )
    };

    ReviewAnalysis {
        negative_hits,
        fake_burst_suspected,
        snippets,
        summary_ru,
        summary_en,
    }
}
