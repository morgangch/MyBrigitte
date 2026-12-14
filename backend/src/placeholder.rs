//! Example responses for the routes of `docs/API.md` that the backend does not implement yet.
//!
//! This is the fake data the web client hardcoded before it was connected to the API
//! (now `web/tests/fixtures/apiData.ts`, still used by the Playwright tests). Serving it here
//! keeps every page usable until the real route exists. Each function is named after its route:
//! delete it, with its handler and its line in `routes/placeholder.rs`, when the real route
//! replaces it.
//!
//! Ids are the ones the dev seed gives to the same rows (`md5('mybrigitte-dev:' || fixture id)`,
//! see `dev/seed/export.ts`), so on a seeded dev database the examples point to real users and
//! teams: presence matches `GET /users`, and a team of `GET /teams` can be picked in `POST /users`.
//!
//! Dates are relative to today in Europe/Paris, like the fixtures.

use chrono::{Days, NaiveDate, SecondsFormat, TimeZone, Utc};
use chrono_tz::Europe::Paris;
use serde_json::{Value, json};

struct TeamRef {
    id: &'static str,
    name: &'static str,
}

struct UserRef {
    id: &'static str,
    first_name: &'static str,
    last_name: &'static str,
}

const DIRECTION: TeamRef = TeamRef {
    id: "7d9d62db-65a5-c8c3-39ec-047d509182b1",
    name: "Direction",
};
const SERVICE_CLIENT: TeamRef = TeamRef {
    id: "17d4475a-f6d6-7bc7-6bfc-bedd938cc682",
    name: "Service client",
};
const OPERATIONS: TeamRef = TeamRef {
    id: "de6cfdde-25b3-604b-dfee-ad7fe0ad4642",
    name: "Opérations",
};
const FINANCE: TeamRef = TeamRef {
    id: "293e3506-28f6-c518-7237-75c8900d0bf7",
    name: "Finance",
};
const IT: TeamRef = TeamRef {
    id: "3e326ce4-ca90-08aa-c8af-2231393e8b37",
    name: "IT",
};
const RH: TeamRef = TeamRef {
    id: "9295245a-bad1-b276-d6d5-746bbac7d533",
    name: "RH",
};

/// The users of the fixtures, in the same order (`USERS.items`).
const USERS: [UserRef; 9] = [
    UserRef {
        id: "3ad124c6-3127-97ca-96d4-a1bd681a7d89",
        first_name: "Léa",
        last_name: "Martin",
    },
    UserRef {
        id: "052a3c1d-e231-f0c9-5215-8fec4593d62a",
        first_name: "Hugo",
        last_name: "Bernard",
    },
    UserRef {
        id: "ad355cea-4354-3b9b-1853-baa7f66a7500",
        first_name: "Inès",
        last_name: "Moreau",
    },
    UserRef {
        id: "caabc7a4-17e6-a535-0acc-a8ab3aa6305d",
        first_name: "Karim",
        last_name: "Haddad",
    },
    UserRef {
        id: "c26e59dd-66ab-9341-c154-404b2f6f6d4e",
        first_name: "Chloé",
        last_name: "Lefèvre",
    },
    UserRef {
        id: "c60681d7-238c-5156-8444-4f35602ffa33",
        first_name: "Mathis",
        last_name: "Dubois",
    },
    UserRef {
        id: "18cdf01d-9c28-a6a2-397c-5f77515a28c5",
        first_name: "Aïcha",
        last_name: "Diallo",
    },
    UserRef {
        id: "8f4f7ec7-0e26-e195-510d-f1493262795c",
        first_name: "Lucas",
        last_name: "Petit",
    },
    UserRef {
        id: "710f3eaf-d7f0-58c3-7827-a8326b0fbbcc",
        first_name: "Emma",
        last_name: "Garnier",
    },
];

/// Today's date in Europe/Paris, the day every example date is relative to.
pub fn paris_today() -> NaiveDate {
    Utc::now().with_timezone(&Paris).date_naive()
}

fn team_ref(team: &TeamRef) -> Value {
    json!({ "id": team.id, "name": team.name })
}

fn user_ref(index: usize) -> Value {
    let user = &USERS[index];
    json!({ "id": user.id, "first_name": user.first_name, "last_name": user.last_name })
}

/// `days_ago` days before `today` (after it when negative).
fn date_of(today: NaiveDate, days_ago: i64) -> NaiveDate {
    let days = Days::new(days_ago.unsigned_abs());
    if days_ago >= 0 {
        today - days
    } else {
        today + days
    }
}

fn date_key(today: NaiveDate, days_ago: i64) -> String {
    date_of(today, days_ago).format("%Y-%m-%d").to_string()
}

/// `hours:minutes` Paris time, `days_ago` days before `today`, as an ISO 8601 UTC datetime.
fn day_at(today: NaiveDate, days_ago: i64, hours: u32, minutes: u32) -> String {
    let local = date_of(today, days_ago)
        .and_hms_opt(hours, minutes, 0)
        .expect("valid time of day");
    Paris
        .from_local_datetime(&local)
        .earliest()
        .expect("working hours never fall in a DST gap")
        .with_timezone(&Utc)
        .to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn rate(part: i64, whole: i64) -> Value {
    if whole > 0 {
        json!(part as f64 / whole as f64 * 100.0)
    } else {
        Value::Null
    }
}

/// `Stats` of one person for one day.
fn day_stats(expected_minutes: i64, worked_minutes: i64, late_minutes: i64) -> Value {
    let expected_days = i64::from(expected_minutes > 0);
    let worked_days = i64::from(worked_minutes > 0);
    let late_days = i64::from(late_minutes > 0);
    json!({
        "worked_minutes": worked_minutes,
        "expected_minutes": expected_minutes,
        "overtime_minutes": (worked_minutes - expected_minutes).max(0),
        "late_minutes": late_minutes,
        "expected_days": expected_days,
        "worked_days": worked_days,
        "late_days": late_days,
        "absent_days": 0,
        "average_weekly_minutes": null,
        "punctuality_rate": rate(worked_days - late_days, worked_days),
        "presence_rate": rate(worked_days, expected_days),
    })
}

/// `Stats` of `member_count` people for one week.
fn team_stats(member_count: i64, average_weekly_minutes: i64, punctuality_rate: f64) -> Value {
    let expected_days = member_count * 5;
    let late_days = (expected_days as f64 * (1.0 - punctuality_rate / 100.0)).round() as i64;
    let expected_minutes = member_count * 2100;
    let worked_minutes = member_count * average_weekly_minutes;
    json!({
        "worked_minutes": worked_minutes,
        "expected_minutes": expected_minutes,
        "overtime_minutes": (worked_minutes - expected_minutes).max(0),
        "late_minutes": late_days * 12,
        "expected_days": expected_days,
        "worked_days": expected_days,
        "late_days": late_days,
        "absent_days": 0,
        "average_weekly_minutes": average_weekly_minutes,
        "punctuality_rate": punctuality_rate,
        "presence_rate": 100,
    })
}

/// `GET /me/work-policy`
pub fn my_work_policy() -> Value {
    let weekly_schedule: Vec<Value> = (1..=5)
        .map(|day_of_week| {
            json!({
                "day_of_week": day_of_week,
                "start_time": "09:00:00",
                "end_time": "17:00:00",
                "expected_break_minutes": 60,
            })
        })
        .collect();
    json!({
        "id": "a8cd9828-3260-d64e-5f1b-970bf95b8889",
        "mode": "fixed",
        "expected_minutes_per_week": null,
        "default_break_minutes": 60,
        "late_tolerance_minutes": 5,
        "effective_from": "2023-03-06",
        "effective_until": null,
        "weekly_schedule": weekly_schedule,
    })
}

/// `GET /me/work-sessions?from=…&to=…`: three closed days, and a session open since this morning.
pub fn my_work_sessions(today: NaiveDate) -> Value {
    let session = |id: &str, start: String, end: Option<String>| json!({ "id": id, "start_time": start, "end_time": end });
    json!({
        "total": 7,
        "items": [
            session("830b6c33-b7c6-e976-b03b-5441ff3d5fbb", day_at(today, 3, 9, 14), Some(day_at(today, 3, 12, 30))),
            session("7acc95c3-4355-0d2d-33d5-f486a472b869", day_at(today, 3, 13, 30), Some(day_at(today, 3, 17, 25))),
            session("c33a7fd4-ffc8-5930-9f80-8b7dd0857846", day_at(today, 2, 8, 56), Some(day_at(today, 2, 12, 15))),
            session("ce4a1f78-7f24-94f3-9445-616c2164eee3", day_at(today, 2, 13, 10), Some(day_at(today, 2, 17, 5))),
            session("6f3fe789-412d-c2e5-8ab7-83a019287fa1", day_at(today, 1, 8, 58), Some(day_at(today, 1, 12, 20))),
            session("71dd19ba-0e1d-b929-7a8c-144857596a1d", day_at(today, 1, 13, 15), Some(day_at(today, 1, 17, 10))),
            session("4712e6d4-1773-fb51-5df8-895bf1eec07c", day_at(today, 0, 8, 52), None),
        ],
    })
}

/// `GET /me/schedule?from=…&to=…`
pub fn my_schedule(today: NaiveDate) -> Value {
    let mut days: Vec<Value> = (0..=3)
        .rev()
        .map(|days_ago| {
            json!({
                "date": date_key(today, days_ago),
                "start_time": "09:00:00",
                "end_time": "17:00:00",
                "break_minutes": 60,
                "expected_minutes": 420,
            })
        })
        .collect();
    days.push(json!({
        "date": date_key(today, -1),
        "start_time": null,
        "end_time": null,
        "break_minutes": 0,
        "expected_minutes": 0,
    }));
    Value::Array(days)
}

/// `GET /me/stats?from=…&to=…`
pub fn my_week_stats() -> Value {
    json!({
        "worked_minutes": 1302,
        "expected_minutes": 1680,
        "overtime_minutes": 42,
        "late_minutes": 14,
        "expected_days": 4,
        "worked_days": 3,
        "late_days": 1,
        "absent_days": 0,
        "average_weekly_minutes": 1302,
        "punctuality_rate": 66.7,
        "presence_rate": 75,
    })
}

/// `GET /me/stats?from=…&to=…&group_by=day`
pub fn my_daily_stats(today: NaiveDate) -> Value {
    let day =
        |days_ago: i64, stats: Value| json!({ "date": date_key(today, days_ago), "stats": stats });
    json!([
        day(3, day_stats(420, 431, 14)),
        day(2, day_stats(420, 434, 0)),
        day(1, day_stats(420, 437, 0)),
        day(0, day_stats(420, 0, 0)),
        day(-1, day_stats(0, 0, 0)),
    ])
}

/// `GET /presence`
pub fn presence(today: NaiveDate) -> Value {
    let row = |user: usize, team: &TeamRef, status: &str, first_clock_in: Option<String>| {
        json!({
            "user": user_ref(user),
            "team": team_ref(team),
            "status": status,
            "first_clock_in": first_clock_in,
        })
    };
    json!([
        row(0, &DIRECTION, "present", Some(day_at(today, 0, 8, 52))),
        row(1, &SERVICE_CLIENT, "present", Some(day_at(today, 0, 8, 47))),
        row(2, &SERVICE_CLIENT, "late", Some(day_at(today, 0, 9, 21))),
        row(3, &OPERATIONS, "present", Some(day_at(today, 0, 7, 58))),
        row(4, &FINANCE, "not_arrived", None),
        row(5, &IT, "present", Some(day_at(today, 0, 9, 2))),
        row(6, &RH, "away", Some(day_at(today, 0, 8, 30))),
        row(7, &IT, "absent", None),
        row(8, &RH, "day_off", None),
    ])
}

/// The items of `GET /teams`, also served one by one by `GET /teams/{id}`.
pub fn teams() -> Vec<Value> {
    let team = |team: &TeamRef,
                description: Option<&str>,
                parent: Option<&TeamRef>,
                managers: &[usize],
                members: &[usize]| {
        json!({
            "id": team.id,
            "name": team.name,
            "description": description,
            "parent": parent.map(team_ref),
            "managers": managers.iter().map(|&index| user_ref(index)).collect::<Vec<_>>(),
            "member_count": members.len(),
            "member_preview": members.iter().map(|&index| user_ref(index)).collect::<Vec<_>>(),
        })
    };
    vec![
        team(
            &DIRECTION,
            Some("Pilotage de Trinity Market"),
            None,
            &[0],
            &[0],
        ),
        team(
            &SERVICE_CLIENT,
            Some("Support et relation clients"),
            Some(&DIRECTION),
            &[1],
            &[1, 2],
        ),
        team(
            &OPERATIONS,
            Some("Logistique et entrepôts"),
            Some(&DIRECTION),
            &[3],
            &[3],
        ),
        team(
            &FINANCE,
            Some("Comptabilité et paie"),
            Some(&DIRECTION),
            &[],
            &[4],
        ),
        team(
            &IT,
            Some("Plateforme e-commerce et outils internes"),
            Some(&DIRECTION),
            &[],
            &[5, 7],
        ),
        team(&RH, None, Some(&DIRECTION), &[6], &[6, 8]),
    ]
}

/// `GET /stats?from=…&to=…&group_by=team`
pub fn team_stats_by_team() -> Value {
    let row = |team: &TeamRef, stats: Value| json!({ "team": team_ref(team), "stats": stats });
    json!([
        row(&DIRECTION, team_stats(1, 2130, 96.0)),
        row(&SERVICE_CLIENT, team_stats(2, 2118, 94.0)),
        row(&OPERATIONS, team_stats(1, 2165, 91.0)),
        row(&FINANCE, team_stats(1, 2080, 97.0)),
        row(&IT, team_stats(2, 2232, 88.0)),
        row(&RH, team_stats(2, 2100, 96.0)),
    ])
}

/// `GET /stats?from=…&to=…&compare=previous`: 128 employees, September 2026 against August.
pub fn report_stats() -> Value {
    json!({
        "current": {
            "worked_minutes": 1206374,
            "expected_minutes": 1182720,
            "overtime_minutes": 17040,
            "late_minutes": 2148,
            "expected_days": 2816,
            "worked_days": 2706,
            "late_days": 179,
            "absent_days": 110,
            "average_weekly_minutes": 2142,
            "punctuality_rate": 93.4,
            "presence_rate": 96.1,
        },
        "previous": {
            "worked_minutes": 1161216,
            "expected_minutes": 1128960,
            "overtime_minutes": 15778,
            "late_minutes": 2412,
            "expected_days": 2688,
            "worked_days": 2572,
            "late_days": 201,
            "absent_days": 116,
            "average_weekly_minutes": 2160,
            "punctuality_rate": 92.2,
            "presence_rate": 95.7,
        },
    })
}

/// `GET /stats?from=…&to=…&group_by=week`: weeks 36 to 40 of 2026.
pub fn report_weekly_stats() -> Value {
    let week = |week_start: &str, stats: Value| json!({ "week_start": week_start, "stats": stats });
    json!([
        week("2026-08-31", team_stats(128, 2130, 93.0)),
        week("2026-09-07", team_stats(128, 2160, 92.0)),
        week("2026-09-14", team_stats(128, 2142, 94.0)),
        week("2026-09-21", team_stats(128, 2118, 95.0)),
        week("2026-09-28", team_stats(128, 2155, 93.0)),
    ])
}

/// `GET /alerts?from=…&to=…`
pub fn alerts() -> Value {
    let alert = |kind: &str, user: usize, team: &TeamRef, date: &str, message: &str| json!({ "type": kind, "user": user_ref(user), "team": team_ref(team), "date": date, "message": message });
    json!({
        "total": 4,
        "items": [
            alert("missing_clock_out", 7, &IT, "2026-09-29", "Départ non pointé, pointage à régulariser"),
            alert("overtime_exceeded", 5, &IT, "2026-09-24", "49h15 travaillées sur la semaine (maximum légal 48h)"),
            alert("late", 2, &SERVICE_CLIENT, "2026-09-22", "3e retard de la semaine"),
            alert("absent", 4, &FINANCE, "2026-09-18", "Absence sans pointage ni congé déclaré"),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;
    use sea_orm::prelude::Uuid;

    // A Monday in winter time (UTC+1).
    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 14).unwrap()
    }

    #[test]
    fn datetimes_are_paris_time_in_utc() {
        assert_eq!(day_at(today(), 0, 8, 52), "2026-12-14T07:52:00.000Z");
        assert_eq!(day_at(today(), 3, 9, 14), "2026-12-11T08:14:00.000Z");
        // Summer time (UTC+2).
        let july = NaiveDate::from_ymd_opt(2026, 7, 1).unwrap();
        assert_eq!(day_at(july, 0, 9, 0), "2026-07-01T07:00:00.000Z");
    }

    #[test]
    fn dates_are_relative_to_today() {
        assert_eq!(date_key(today(), 3), "2026-12-11");
        assert_eq!(date_key(today(), -1), "2026-12-15");

        let schedule = my_schedule(today());
        let dates: Vec<&str> = schedule
            .as_array()
            .unwrap()
            .iter()
            .map(|day| day["date"].as_str().unwrap())
            .collect();
        assert_eq!(
            dates,
            [
                "2026-12-11",
                "2026-12-12",
                "2026-12-13",
                "2026-12-14",
                "2026-12-15"
            ]
        );
    }

    #[test]
    fn only_the_last_session_is_open_and_started_today() {
        let sessions = my_work_sessions(today());
        let items = sessions["items"].as_array().unwrap();
        assert_eq!(sessions["total"], items.len());

        let open: Vec<&Value> = items
            .iter()
            .filter(|session| session["end_time"].is_null())
            .collect();
        assert_eq!(open.len(), 1);
        let start = DateTime::parse_from_rfc3339(open[0]["start_time"].as_str().unwrap()).unwrap();
        assert_eq!(start.with_timezone(&Paris).date_naive(), today());
    }

    #[test]
    fn computed_stats_match_the_fixtures() {
        let late_day = day_stats(420, 431, 14);
        assert_eq!(late_day["overtime_minutes"], 11);
        assert_eq!(late_day["punctuality_rate"], 0.0);
        assert_eq!(late_day["presence_rate"], 100.0);
        assert!(day_stats(0, 0, 0)["punctuality_rate"].is_null());

        let it = team_stats(2, 2232, 88.0);
        assert_eq!(it["late_days"], 1);
        assert_eq!(it["late_minutes"], 12);
        assert_eq!(it["overtime_minutes"], 264);
    }

    #[test]
    fn every_id_is_a_uuid() {
        fn check(value: &Value) {
            match value {
                Value::Object(map) => {
                    if let Some(Value::String(id)) = map.get("id") {
                        assert!(Uuid::parse_str(id).is_ok(), "invalid id {id}");
                    }
                    map.values().for_each(check);
                }
                Value::Array(items) => items.iter().for_each(check),
                _ => {}
            }
        }
        for value in [
            my_work_policy(),
            my_work_sessions(today()),
            presence(today()),
            Value::Array(teams()),
            team_stats_by_team(),
            alerts(),
        ] {
            check(&value);
        }
    }
}
