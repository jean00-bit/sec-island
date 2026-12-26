//! The same phrases as they are written in Brazil: "reunião amanhã às 15h".

use super::{Clock, DAY_MIN, Day, LINKS, MOST_IN, Month, Words, day_number, hour_minute, named, next_date};

/// Monday first. "Segunda" is also "second", so these need something around them.
const WEEKDAYS: [&str; 7] = ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"];
const MONTHS: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
/// Words that belong to the day after them.
const DAY_LINKS: [&str; 16] = ["na", "no", "nesta", "neste", "esta", "este", "em", "para", "pra", "até", "próxima", "próximo", "proxima", "proximo", "dia", "da"];
/// Words that belong to the time after them, besides `LINKS`.
const TIME_LINKS: [&str; 3] = ["para", "pra", "até"];
/// What makes "segunda", "quarta"… an ordinal: "segunda via", "quarta parcela".
const ORDINAL_OF: [&str; 10] = ["via", "mão", "mao", "vez", "parcela", "fase", "etapa", "opção", "chamada", "parte"];

/// Takes `n` words from `i` on, and what leads up to them.
fn take(w: &mut Words, i: usize, n: usize, links: &[&str]) {
    w.take(i, n);
    let mut b = i;
    while b > 0 && (w.used[b - 1] || LINKS.contains(&w.before(b)) || links.contains(&w.before(b))) {
        b -= 1;
        w.used[b] = true;
    }
}

/// "15h", "15h30", "15hs".
fn h_time(s: &str) -> Option<(u32, u32)> {
    let (h, rest) = s.split_once('h')?;
    let digits = |s: &str| !s.is_empty() && s.len() <= 2 && s.bytes().all(|b| b.is_ascii_digit());
    let minute = match rest.strip_suffix("min").unwrap_or(rest) {
        "" | "s" | "rs" => 0,
        m if m.len() == 2 && digits(m) => m.parse().ok().filter(|m| *m < 60)?,
        _ => return None,
    };
    let hour: u32 = digits(h).then(|| h.parse().ok()).flatten().filter(|h| *h < 24)?;
    Some((hour, minute))
}

/// The time that starts at word `i`, taken from the words.
pub(super) fn clock_at(w: &mut Words, i: usize) -> Option<Clock> {
    let exact = |minute| Clock { minute, either: false };
    let word = w.at(i).trim_start_matches('@');
    let fixed = match word {
        "meio-dia" => Some((exact(12 * 60), 1)),
        "meia-noite" => Some((exact(DAY_MIN), 1)),
        "meio" if w.at(i + 1) == "dia" => Some((exact(12 * 60), 2)),
        "meia" if w.at(i + 1) == "noite" => Some((exact(DAY_MIN), 2)),
        _ => None,
    };
    if let Some((c, n)) = fixed {
        take(w, i, n, &TIME_LINKS);
        return Some(c);
    }

    let written = h_time(word);
    let (h, mut minute) = written.or_else(|| hour_minute(word).filter(|(h, _)| *h < 24))?;
    let mut n = 1;
    // "às 9 e meia"
    let half_hour = minute == 0 && w.at(i + n) == "e" && w.at(i + n + 1) == "meia";
    if half_hour {
        minute = 30;
        n += 2;
    }
    let hours_word = matches!(w.at(i + n), "horas" | "hora" | "hrs" | "hs" | "h");
    if hours_word {
        n += 1;
    }
    // "8 da noite", "4 da tarde"
    let part = (w.at(i + n) == "da")
        .then(|| match w.at(i + n + 1) {
            "manhã" | "manha" => Some(h),
            "tarde" => Some(h % 12 + 12),
            "noite" => Some(if h == 12 { 24 } else { h % 12 + 12 }),
            _ => None,
        })
        .flatten()
        .filter(|_| (1..=12).contains(&h));
    if part.is_some() {
        n += 2;
    }

    // "por 2h", "de 2 horas": how long, not when.
    let lasts = matches!(w.before(i), "por" | "durante") || (w.before(i) == "de" && h <= 5);
    if lasts && part.is_none() && (written.is_some() || hours_word) {
        return None;
    }
    let marked = w.before(i) == "às";
    let led = marked || matches!(w.before(i), "as" | "à" | "pelas" | "das");
    let ends = i + n == w.low.len() || w.used.get(i + n) == Some(&true);
    if !(written.is_some() || part.is_some() || marked || (hours_word && (led || ends)) || (half_hour && led)) {
        return None;
    }
    let either = written.is_none() && part.is_none() && (1..12).contains(&h) && !word.starts_with('0');
    let c = Clock { minute: i64::from(part.unwrap_or(h) * 60 + minute), either };
    take(w, i, n, &TIME_LINKS);
    Some(c)
}

/// "daqui a 10 minutos", "em meia hora", "em 2 semanas": minutes from now.
pub(super) fn find_in(w: &mut Words) -> Option<i64> {
    for i in 0..w.low.len() {
        let j = match w.at(i) {
            "em" => i + 1,
            "daqui" if w.at(i + 1) == "a" => i + 2,
            "daqui" => i + 1,
            _ => continue,
        };
        if w.at(j) == "meia" && w.at(j + 1) == "hora" {
            w.take(i, j + 2 - i);
            return Some(30);
        }
        let word = w.at(j);
        let (number, unit) = word.split_at(word.find(|c: char| !c.is_ascii_digit()).unwrap_or(word.len()));
        let (n, unit, last) = match (number, unit) {
            ("", "um" | "uma") => (1, w.at(j + 1), j + 1),
            ("", _) => continue,
            (n, "") => (n.parse().unwrap_or(0), w.at(j + 1), j + 1),
            (n, unit) => (n.parse().unwrap_or(0), unit, j),
        };
        let each = match unit {
            "m" | "min" | "mins" | "minuto" | "minutos" => 1,
            "h" | "hora" | "horas" => 60,
            "dia" | "dias" => DAY_MIN,
            "semana" | "semanas" => 7 * DAY_MIN,
            _ => continue,
        };
        if (1..=MOST_IN).contains(&n) {
            w.take(i, last + 1 - i);
            return Some(n * each);
        }
    }
    None
}

/// Which weekday `s` names, and whether it can be nothing else.
fn weekday(s: &str) -> Option<(usize, bool)> {
    let (name, feira) = s.strip_suffix("-feira").map_or((s, false), |n| (n, true));
    let name = match name {
        "terca" => "terça",
        "sabado" => "sábado",
        other => other,
    };
    let n = WEEKDAYS.iter().position(|d| *d == name)?;
    Some((n, feira || n >= 5))
}

/// Whether a day starts at word `i`: "amanhã", "na sexta".
pub(super) fn day_starts(w: &Words, i: usize) -> bool {
    let i = if DAY_LINKS.contains(&w.at(i)) { i + 1 } else { i };
    matches!(w.at(i), "hoje" | "amanhã" | "amanha" | "depois") || weekday(w.at(i)).is_some()
}

/// There is such a day.
fn exists(day: Day) -> bool {
    Month::of(Day::from_number(day.number())) == Month::of(day)
}

/// The next day of the month with this number.
fn next_of_month(day: u8, today: Day) -> Option<Day> {
    (0..=12).find_map(|ahead| {
        let months = i32::from(today.month) - 1 + ahead;
        let date = Day { year: today.year + months / 12, month: (months % 12 + 1) as u8, day };
        (exists(date) && date >= today).then_some(date)
    })
}

/// "20/12" or "15/01/2027". Without a year, "3/12" needs "dia" or the like.
fn slash_date(s: &str, before: &str, today: Day) -> Option<Day> {
    let number = |s: &str, most: usize| (!s.is_empty() && s.len() <= most && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<i32>().ok()).flatten();
    let mut parts = s.split('/');
    let (d, m, year) = (parts.next()?, parts.next()?, parts.next());
    if parts.next().is_some() {
        return None;
    }
    let day = u8::try_from(number(d, 2).filter(|d| (1..=31).contains(d))?).ok()?;
    let month = u8::try_from(number(m, 2).filter(|m| (1..=12).contains(m))?).ok()?;
    if let Some(year) = year {
        let year = number(year, 4).map(|y| if y < 100 { y + 2000 } else { y })?;
        let date = Day { year, month, day };
        return exists(date).then_some(date);
    }
    let led = matches!(before, "dia" | "em" | "para" | "pra" | "até");
    let whole = d.len() == 2 && m.len() == 2 && !matches!(before, "parcela" | "parcelas" | "parc");
    if !(led || whole) {
        return None;
    }
    next_date(month, day, today)
}

/// The day that starts at word `i`, taken from the words; `true` for tonight.
pub(super) fn day_at(w: &mut Words, i: usize, time: Option<usize>, today: Day) -> Option<(Day, bool)> {
    let in_days = |n| Day::from_number(today.number() + n);
    let tomorrow = |s: &str| matches!(s, "amanhã" | "amanha");
    let ahead = match w.at(i) {
        "hoje" => Some((0, 1)),
        s if tomorrow(s) => Some((1, 1)),
        "depois" if w.at(i + 1) == "de" && tomorrow(w.at(i + 2)) => Some((2, 3)),
        "semana" if w.at(i + 1) == "que" && w.at(i + 2) == "vem" => Some((7, 3)),
        "próxima" | "proxima" if w.at(i + 1) == "semana" => Some((7, 2)),
        _ => None,
    };
    let night = matches!(w.at(i), "esta" | "nesta") && w.at(i + 1) == "noite";
    if night {
        take(w, i, 2, &DAY_LINKS);
        return Some((today, true));
    }
    if let Some((days, n)) = ahead {
        // The part of the day after it.
        let (more, tonight) = match (w.at(i + n), w.at(i + n + 1)) {
            ("à" | "a" | "de", "noite") => (2, true),
            ("de", "manhã" | "manha") => (2, false),
            _ => (0, false),
        };
        take(w, i, n + more, &DAY_LINKS);
        return Some((in_days(days), tonight));
    }

    if let Some((on, mut sure)) = weekday(w.at(i)) {
        let mut n = 1;
        if w.at(i + 1) == "feira" {
            n += 1;
            sure = true;
        }
        if w.at(i + n) == "que" && w.at(i + n + 1) == "vem" {
            n += 2;
            sure = true;
        }
        let by_time = time.is_some() && ((i > 0 && w.used[i - 1]) || w.used.get(i + n) == Some(&true));
        let led = DAY_LINKS.contains(&w.before(i));
        let ordinal = ORDINAL_OF.contains(&w.at(i + n));
        if sure || (!ordinal && (led || by_time || i + n == w.low.len())) {
            let days = (on as i64 - i64::from(today.weekday())).rem_euclid(7);
            take(w, i, n, &DAY_LINKS);
            // A day by its name is never today, as in English.
            return Some((in_days(if days == 0 { 7 } else { days }), false));
        }
        return None;
    }

    // "12 de dezembro", "30 dez"
    if let Some(day) = day_number(w.at(i)) {
        let (at, n) = if w.at(i + 1) == "de" { (i + 2, 3) } else { (i + 1, 2) };
        let free = w.used.get(at).is_some_and(|used| !used);
        if let Some(month) = named(&MONTHS, w.at(at)).filter(|_| free) {
            let date = next_date(month as u8 + 1, day, today)?;
            take(w, i, n, &DAY_LINKS);
            return Some((date, false));
        }
        if w.before(i) == "dia" && w.at(i).bytes().all(|b| b.is_ascii_digit()) {
            let date = next_of_month(day, today)?;
            take(w, i, 1, &DAY_LINKS);
            return Some((date, false));
        }
    }

    let date = slash_date(w.at(i), w.before(i), today)?;
    take(w, i, 1, &DAY_LINKS);
    Some((date, false))
}

#[cfg(test)]
mod tests {
    use super::super::{DAY_MIN, Day, Why, read};

    /// A Monday, 14:05.
    const TODAY: Day = Day { year: 2026, month: 12, day: 7 };

    fn now() -> i64 {
        TODAY.number() * DAY_MIN + 14 * 60 + 5
    }

    /// What, days from today, and the time.
    fn got(text: &str) -> (String, i64, String) {
        let (what, at) = read(text, TODAY, now()).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        let m = at.rem_euclid(DAY_MIN);
        (what, at.div_euclid(DAY_MIN) - TODAY.number(), format!("{}:{:02}", m / 60, m % 60))
    }

    fn is(what: &str, days: i64, time: &str) -> (String, i64, String) {
        (what.into(), days, time.into())
    }

    #[test]
    fn tomorrow_is_not_today() {
        assert_eq!(got("Reunião amanhã 15:30"), is("Reunião", 1, "15:30"));
        assert_eq!(got("pagar boleto amanha"), is("Pagar boleto", 1, "9:00"));
        assert_eq!(got("pagar boleto hoje 17h"), is("Pagar boleto", 0, "17:00"));
        assert_eq!(got("vistoria depois de amanhã 8h30"), is("Vistoria", 2, "8:30"));
        assert_eq!(got("jogo hoje à noite"), is("Jogo", 0, "20:00"));
        assert_eq!(got("ligar amanhã de manhã"), is("Ligar", 1, "9:00"));
        assert_eq!(got("relatório semana que vem"), is("Relatório", 7, "9:00"));
    }

    #[test]
    fn weekdays_by_name() {
        assert_eq!(got("dentista sexta-feira 10h"), is("Dentista", 4, "10:00"));
        assert_eq!(got("dentista na sexta às 10"), is("Dentista", 4, "10:00"));
        assert_eq!(got("dentista sexta feira"), is("Dentista", 4, "9:00"));
        assert_eq!(got("vistoria sábado"), is("Vistoria", 5, "9:00"));
        assert_eq!(got("almoço domingo 12h"), is("Almoço", 6, "12:00"));
        assert_eq!(got("ligar para Ana na segunda 9h"), is("Ligar para Ana", 7, "9:00"));
        assert_eq!(got("ligar para Ana próxima terça"), is("Ligar para Ana", 1, "9:00"));
        assert_eq!(got("reunião quarta que vem 14h"), is("Reunião", 2, "14:00"));
        assert_eq!(got("Quinta-feira renovar apólice"), is("Renovar apólice", 3, "9:00"));
        assert_eq!(got("entregar proposta para sexta"), is("Entregar proposta", 4, "9:00"));
    }

    #[test]
    fn hours_as_written_here() {
        assert_eq!(got("reunião 15h"), is("Reunião", 0, "15:00"));
        assert_eq!(got("reunião 9h"), is("Reunião", 1, "9:00"));
        assert_eq!(got("reunião 16h45"), is("Reunião", 0, "16:45"));
        assert_eq!(got("reunião às 15 com João"), is("Reunião com João", 0, "15:00"));
        assert_eq!(got("reunião 18 horas"), is("Reunião", 0, "18:00"));
        assert_eq!(got("reunião as 15 amanhã"), is("Reunião", 1, "15:00"));
        assert_eq!(got("café às 4 da tarde"), is("Café", 0, "16:00"));
        assert_eq!(got("jantar 8 da noite"), is("Jantar", 0, "20:00"));
        assert_eq!(got("correr amanhã 7 da manhã"), is("Correr", 1, "7:00"));
        assert_eq!(got("almoço ao meio-dia"), is("Almoço", 1, "12:00"));
        assert_eq!(got("virada meia-noite"), is("Virada", 1, "0:00"));
        assert_eq!(got("aula amanhã às 9 e meia"), is("Aula", 1, "9:30"));
        assert_eq!(got("entregar até as 18h"), is("Entregar", 0, "18:00"));
    }

    #[test]
    fn so_long_from_now() {
        assert_eq!(got("café daqui a 10 minutos"), is("Café", 0, "14:15"));
        assert_eq!(got("retornar ligação em 2 horas"), is("Retornar ligação", 0, "16:05"));
        assert_eq!(got("tirar o bolo daqui a meia hora"), is("Tirar o bolo", 0, "14:35"));
        assert_eq!(got("sair em uma hora"), is("Sair", 0, "15:05"));
        assert_eq!(got("cobrar daqui 3 dias"), is("Cobrar", 3, "9:00"));
        assert_eq!(got("me lembre de regar daqui a 2 semanas"), is("Regar", 14, "9:00"));
    }

    #[test]
    fn dates() {
        assert_eq!(got("renovar dia 30"), is("Renovar", 23, "9:00"));
        assert_eq!(got("renovar no dia 3"), is("Renovar", 27, "9:00"));
        assert_eq!(got("aniversário 12 de dezembro"), is("Aniversário", 5, "9:00"));
        assert_eq!(got("vistoria dia 15 de janeiro às 10h"), is("Vistoria", 39, "10:00"));
        assert_eq!(got("vencimento 20/12"), is("Vencimento", 13, "9:00"));
        assert_eq!(got("entregar dia 5/1 9h"), is("Entregar", 29, "9:00"));
        assert_eq!(got("renovação 15/01/2027"), is("Renovação", 39, "9:00"));
    }

    #[test]
    fn what_is_no_day_or_hour_stays_text() {
        // "Segunda via" is a copy of a bill, "parcela 03/12" an instalment.
        assert_eq!(got("enviar segunda via do boleto 17h"), is("Enviar segunda via do boleto", 0, "17:00"));
        assert_eq!(got("cobrar parcela 03/12 17h"), is("Cobrar parcela 03/12", 0, "17:00"));
        assert_eq!(got("limpar as 3 salas 17h"), is("Limpar as 3 salas", 0, "17:00"));
        assert_eq!(got("plantão 24h amanhã"), is("Plantão 24h", 1, "9:00"));
        assert_eq!(got("carro de segunda mão 17h"), is("Carro de segunda mão", 0, "17:00"));
        // How long something lasts is no hour.
        assert_eq!(got("treinamento de 1h amanhã"), is("Treinamento de 1h", 1, "9:00"));
        assert_eq!(got("aula por 2h amanhã"), is("Aula por 2h", 1, "9:00"));
        assert_eq!(got("folga de 2 horas amanhã 15h"), is("Folga de 2 horas", 1, "15:00"));
        assert_eq!(read("pedir folga de 2 horas", TODAY, now()), Err(Why::NoTime));
        for text in ["segunda via do boleto", "comprar 2 pães", "ligar para 12 clientes"] {
            assert_eq!(read(text, TODAY, now()), Err(Why::NoTime), "{text}");
        }
    }
}
