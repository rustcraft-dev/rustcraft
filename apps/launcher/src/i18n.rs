//! The launcher's texts, in the files of `lang/` (`<code>.ron`, a map of key to text, as the
//! game's `assets/lang/`), embedded in the binary. English has every key; a language that lacks
//! one, or whose file is empty, takes the English text of that key.
//!
//! A text is added by naming its key in `texts!` and giving it in `lang/en.ron`.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::config::Language;

macro_rules! texts {
    ($($key:ident,)*) => {
        pub struct Texts {
            $(pub $key: &'static str,)*
        }

        /// The key of every text.
        #[cfg(test)]
        pub const KEYS: &[&str] = &[$(stringify!($key),)*];

        impl Texts {
            fn build(text: impl Fn(&'static str) -> &'static str) -> Self {
                Self { $($key: text(stringify!($key)),)* }
            }
        }
    };
}

texts! {
    launcher,
    nav_wiki,
    nav_discord,
    nav_settings,
    tab_play,
    tab_installations,
    tab_patch_notes,
    account_signed_in,
    not_signed_in,
    friends_open_hint,
    friend_show,
    copy_name,
    name_copied,
    join,
    join_hint,
    join_hint_test,
    downloading_version,
    show_download,
    launcher_update,
    restart_to_update,
    restart_after_game,
    download_launcher,
    download_launcher_hint,
    startup_checking,
    startup_downloading,
    startup_verifying,
    startup_restarting,
    update_rolled_back,
    auto_update,
    auto_update_hint,
    auto_update_unavailable,
    move_to_applications,
    offline,
    play,
    install,
    update,
    playing,
    size_to_download,
    downloading_progress,
    stage_verify,
    stage_unpack,
    cancel,
    resumes_later,
    read_patch_notes,
    manage_installations,
    channel_stable,
    channel_nightly,
    channel_older,
    older_versions,
    older_range,
    older_shortcut_hint,
    solo,
    play_older,
    older_solo_only,
    older_banner_before,
    older_banner_after,
    older_back,
    older_show_unavailable,
    older_released,
    older_signed,
    older_unavailable,
    older_not_for_system,
    older_full_notes,
    older_none,
    older_folder_apart,
    older_patched,
    reading_index,
    no_version_for_installation,
    search_installations,
    sort_by,
    sort_last_played,
    sort_name,
    new_installation,
    no_installation_found,
    downloading_percent,
    last_played,
    never_played,
    no_version_yet,
    play_short,
    playing_short,
    section_shortcuts,
    section_installations,
    shortcut_hint,
    no_installation_yet,
    remove_old_nightly,
    remove_old_nightlies,
    remove_old_nightlies_hint,
    remove_nightlies_title,
    remove_nightlies_body,
    open_folder,
    more_actions,
    edit,
    duplicate,
    copy_of,
    delete,
    edit_installation,
    new_installation_name,
    icon,
    name,
    version,
    choose_version,
    installed,
    game_folder,
    folder_own,
    folder_copy,
    folder_share,
    folder_default,
    more_options,
    game_arguments,
    before_older_worlds,
    policy_ask,
    policy_backup,
    policy_play,
    save,
    create,
    worlds_copied,
    copy_failed,
    all_patch_notes,
    newer,
    older,
    news_of_nightly,
    news_of_version,
    release_page,
    notes_unreachable,
    no_notes,
    index_unreachable,
    protocol_changed,
    settings_launcher,
    settings_folder,
    settings_about,
    language,
    language_system,
    language_machine,
    show_nightly,
    reduced_motion,
    reduced_motion_hint,
    show_nightly_hint,
    launcher_folder,
    open,
    fonts_credit,
    older_worlds_title,
    older_worlds_explain,
    format_n,
    format_unknown,
    backup_then_play,
    play_without_backup,
    always_for_installation,
    backups_kept,
    backup_and_play,
    game_stopped,
    exit_code,
    killed,
    after_minutes,
    end_of_log,
    relaunch,
    play_previous,
    same_worlds,
    copy_report,
    copied,
    copy_report_hint,
    open_log,
    report_on_discord,
    community,
    close,
    delete_title,
    delete_explain,
    delete_blocked,
    delete_worlds_too,
    save_failed,
    unknown_version,
    no_build_for_system,
    already_running,
    no_index_yet,
    official_plays_stable,
    no_build_for_test,
    nightly_on_test,
    worlds_too_new,
    backup_failed,
    settings_sync_failed,
    launch_failed,
    open_failed,
    install_failed,
    update_failed,
    error_damaged,
    error_signature,
    error_no_game,
    error_network,
    error_disk_full,
    join_needs_newer,
    just_now,
    minutes_ago,
    hours_ago,
    days_ago,
    log_in_hint,
    sign_in_title,
    sign_up_title,
    sign_in_intro,
    account_service,
    username,
    password,
    confirm_password,
    log_in,
    create_account,
    logging_in,
    creating_account,
    no_account_yet,
    create_one,
    have_account,
    log_in_instead,
    play_without_account,
    offline_still_works,
    username_rules,
    password_rules,
    password_too_long,
    enter_username,
    enter_password,
    passwords_differ,
    bad_credentials,
    username_taken,
    rate_limited,
    signups_closed,
    account_unreachable,
    hub_malformed,
    account_save_failed,
    logged_in_as,
    logged_out,
    log_out,
    recovery_title,
    recovery_explain,
    copy_code,
    wrote_it_down,
    months,
    date,
    account_loading,
    account_failed,
    try_again,
    account_signed_out,
    account_on_web,
    account_since,
    account_skin,
    stat_played,
    stat_won,
    stat_coins,
    admin,
    admin_hint,
    friends_title,
    friends_online_count,
    add_friend_placeholder,
    add_friend,
    sending,
    tab_friends_count,
    tab_requests,
    tab_requests_count,
    tab_blocked,
    group_online,
    group_offline,
    group_received,
    group_sent,
    incoming_line,
    outgoing_line,
    blocked_line,
    accept,
    decline,
    block,
    unblock,
    remove,
    remove_title,
    remove_body,
    block_title,
    block_body,
    request_sent,
    now_friends,
    request_declined,
    request_cancelled,
    friend_removed,
    player_blocked,
    player_unblocked,
    saved,
    yourself,
    no_such_player,
    requests_closed,
    too_many_friends,
    friends_rate_limited,
    not_friends,
    friends_failed,
    empty_friends,
    empty_friends_line,
    empty_requests,
    empty_requests_line,
    empty_blocked,
    empty_blocked_line,
    friends_since_today,
    friends_for_a_day,
    friends_for_days,
    friends_foot,
    presence_offline,
    presence_seen,
    presence_menus,
    presence_solo,
    presence_lobby,
    presence_game,
    presence_realm,
    presence_a_realm,
    presence_hosting,
    presence_guest,
    presence_guest_hidden,
    presence_elsewhere,
    presence_sidebar_menus,
    presence_sidebar_lobby,
    presence_sidebar_realm,
    presence_waiting,
    presence_online,
    friend_settings,
    accept_requests,
    appear_offline,
    appear_offline_note,
    cloud_title,
    cloud_count,
    cloud_none,
    cloud_admins_only,
    cloud_failed,
    cloud_used,
    backup_kept,
    download,
    downloading_world,
    world_saved,
    world_download_failed,
    delete_world_title,
    delete_world_body,
    world_deleted,
    launching,
    playing_for,
    picture,
    requests_waiting,
    request_waiting,
    sort_custom,
    not_downloaded,
    no_worlds,
    one_world,
    n_worlds,
    card_folder_own,
    card_folder_shared_by,
    card_folder_shared_with,
    card_folder_default,
    storage_versions,
    storage_worlds,
    storage_backups,
    measuring,
    free_space,
    free_space_hint,
    free_space_title,
    free_space_explain,
    free_space_nothing,
    free_space_button,
    free_space_done,
    unsaved_changes,
    unsaved_keys,
    new_installation_unsaved,
    create_keys,
    no_worlds_yet,
    delete_stays,
    delete_stays_measured,
    delete_folder_goes,
    keep,
    report_copied,
    yesterday,
    on_day,
    at_time,
    filter_stable,
    filter_nightly,
    filter_older,
    search_notes,
    no_match,
    searching_notes,
    count_new,
    count_fixes,
    count_other,
    count_new_one,
    count_fix_one,
    count_other_one,
    version_installed,
    not_installed,
    install_version,
    play_version,
    contents,
    new_badge,
    official_network,
    test_network,
    after_launch,
    after_keep,
    after_minimize,
    after_close,
    reopen_after_game,
    reopen_needs_minimize,
    settings_updates,
    check_now,
    checking,
    last_check,
    never_checked,
    launcher_available,
    launcher_up_to_date,
    latest_game,
    settings_storage,
    used_by,
    used_by_nothing,
    remove_unused,
    remove_unused_none,
    cache,
    cache_hint,
    clear_cache,
    cache_cleared,
    world_backups,
    no_backups,
    backup_copies,
    logs_folder,
    backups_folder,
    settings_appearance,
    copy_diagnostics,
    diagnostics_copied,
    show_password,
    hide_password,
}

/// The lang files, by code: one for each [`Language`].
pub const FILES: &[(&str, &str)] = &[
    ("en", include_str!("../lang/en.ron")),
    ("fr", include_str!("../lang/fr.ron")),
    ("pt", include_str!("../lang/pt.ron")),
    ("es", include_str!("../lang/es.ron")),
    ("de", include_str!("../lang/de.ron")),
    ("it", include_str!("../lang/it.ron")),
    ("nl", include_str!("../lang/nl.ron")),
    ("pl", include_str!("../lang/pl.ron")),
    ("tr", include_str!("../lang/tr.ron")),
    ("cs", include_str!("../lang/cs.ron")),
    ("sv", include_str!("../lang/sv.ron")),
    ("id", include_str!("../lang/id.ron")),
    ("hu", include_str!("../lang/hu.ron")),
    ("ru", include_str!("../lang/ru.ron")),
    ("uk", include_str!("../lang/uk.ron")),
    ("vi", include_str!("../lang/vi.ron")),
    ("ja", include_str!("../lang/ja.ron")),
    ("zh-Hans", include_str!("../lang/zh-Hans.ron")),
    ("zh-Hant", include_str!("../lang/zh-Hant.ron")),
    ("ko", include_str!("../lang/ko.ron")),
];

/// The texts of the file of `code`, none when it has none or does not read.
pub fn file(code: &str) -> HashMap<String, String> {
    FILES
        .iter()
        .find(|(name, _)| *name == code)
        .and_then(|(_, text)| ron::from_str(text).ok())
        .unwrap_or_default()
}

/// Whether the file of `language` has a text of its own: the selector offers those only.
pub fn translated(language: Language) -> bool {
    language == Language::English || !file(language.code()).is_empty()
}

/// The texts of `language`, read from its file once, the English one behind it.
pub fn of(language: Language) -> &'static Texts {
    static TEXTS: [OnceLock<Texts>; Language::ALL.len()] =
        [const { OnceLock::new() }; Language::ALL.len()];
    let index = Language::ALL
        .iter()
        .position(|l| *l == language)
        .unwrap_or_default();
    TEXTS[index].get_or_init(|| {
        let english = file("en");
        let own = if language == Language::English {
            HashMap::new()
        } else {
            file(language.code())
        };
        Texts::build(|key| match own.get(key).or_else(|| english.get(key)) {
            Some(text) => Box::leak(text.clone().into_boxed_str()),
            None => key,
        })
    })
}

/// The texts of the chosen language, or the system language when none is chosen.
pub fn texts(language: Option<Language>) -> &'static Texts {
    of(Language::resolve(language))
}

/// `template` with each `{}` replaced by the next of `values`.
pub fn fill(template: &str, values: &[&str]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut values = values.iter();
    let mut rest = template;
    while let Some(at) = rest.find("{}") {
        out.push_str(&rest[..at]);
        out.push_str(values.next().copied().unwrap_or(""));
        rest = &rest[at + 2..];
    }
    out.push_str(rest);
    out
}

/// How long ago `at` (seconds since 1970) was.
pub fn ago(t: &Texts, at: u64) -> String {
    ago_secs(t, crate::config::now().saturating_sub(at))
}

/// How long ago something `seconds` old was.
pub fn ago_secs(t: &Texts, seconds: u64) -> String {
    match seconds {
        0..60 => t.just_now.to_string(),
        60..3600 => fill(t.minutes_ago, &[&(seconds / 60).to_string()]),
        3600..86400 => fill(t.hours_ago, &[&(seconds / 3600).to_string()]),
        86400..172_800 => t.yesterday.to_string(),
        _ if seconds < MONTH => fill(t.days_ago, &[&(seconds / 86400).to_string()]),
        // Past a month, the day says more than a count
        _ => fill(
            t.on_day,
            &[&day(t, crate::config::now().saturating_sub(seconds))],
        ),
    }
}

/// How old a date may be and still be said in days.
const MONTH: u64 = 30 * 86_400;

/// `at` in full, for the tooltip of a relative date: its day and its time, in UTC.
pub fn full_date(t: &Texts, at: u64) -> String {
    let minutes = at % 86_400 / 60;
    fill(
        t.at_time,
        &[
            &day(t, at),
            &format!("{:02}:{:02}", minutes / 60, minutes % 60),
        ],
    )
}

/// The seconds since 1970 of a day of the civil calendar (Howard Hinnant's
/// `days_from_civil`), at midnight UTC.
pub fn epoch_of(year: i64, month: u32, day: u32) -> Option<u64> {
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(month);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days).ok().map(|d| d * 86_400)
}

/// `2026-12-12T21:15:25Z`, or only its day, as seconds since 1970.
pub fn parse_time(text: &str) -> Option<u64> {
    let number = |range: std::ops::Range<usize>| text.get(range)?.parse::<u32>().ok();
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let midnight = epoch_of(i64::from(year), month, day)?;
    let clock = (|| Some(number(11..13)? * 3600 + number(14..16)? * 60 + number(17..19)?))();
    Some(midnight + u64::from(clock.unwrap_or(0)))
}

/// The day of `at` (seconds since 1970, UTC), as people write it: `Sep 9, 2026`, `9 sept. 2026`.
pub fn day(t: &Texts, at: u64) -> String {
    // Days since 1970 to a civil date (Howard Hinnant's `civil_from_days`)
    let z = (at / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    let month = t.months.split(' ').nth((m - 1) as usize).unwrap_or("");
    t.date
        .replace("%m", month)
        .replace("%d", &d.to_string())
        .replace("%y", &y.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_written_with_its_month_and_year() {
        for t in Language::ALL.map(of) {
            assert_eq!(t.months.split(' ').count(), 12); // hygiene: twelve months a year, by definition
            let months: Vec<&str> = t.months.split(' ').collect();
            // 2026-09-09 12:00 UTC
            let shown = day(t, 1_788_955_200);
            assert!(shown.contains("2026") && shown.contains('9'), "{shown}");
            assert!(shown.contains(months[8]), "{shown}");
            assert!(day(t, 0).contains("1970"));
            // 2024-12-31, the last day of a leap year
            let last = day(t, 1_735_646_400);
            assert!(last.contains("2024") && last.contains("31") && last.contains(months[11]));
        }
    }

    #[test]
    fn a_relative_date_grows_with_its_age_and_gives_way_to_the_day() {
        for t in Language::ALL.map(of) {
            let ages = [0, 120, 7200, 100_000, 5 * 86_400, 90 * 86_400];
            let said: Vec<String> = ages.iter().map(|a| ago_secs(t, *a)).collect();
            // Each age reads differently from the one before it
            assert!(said.windows(2).all(|w| w[0] != w[1]), "{said:?}");
            assert_eq!(said[3], t.yesterday);
            // An old date names its year
            let year = day(t, crate::config::now() - 90 * 86_400);
            assert!(
                said[5].contains(year.rsplit(' ').next().unwrap()),
                "{}",
                said[5]
            );
        }
    }

    #[test]
    fn a_time_written_by_the_index_reads_back_as_the_same_day() {
        for at in [0, 1_735_646_400, 1_788_955_200 + 3_725] {
            assert_eq!(epoch_of(1970, 1, 1), Some(0));
            let shown = full_date(of(Language::English), at);
            assert!(shown.contains(&day(of(Language::English), at)), "{shown}");
        }
        // 2026-09-09 12:00 UTC, written as the CI writes it
        assert_eq!(parse_time("2026-09-09T12:00:00Z"), Some(1_788_955_200));
        assert_eq!(parse_time("2026-09-09"), Some(1_788_955_200 - 12 * 3600));
        assert_eq!(parse_time("not a date"), None);
        assert!(full_date(of(Language::French), 1_788_955_200 + 3_725).contains("13:02"));
    }

    #[test]
    fn values_fill_their_places_in_order() {
        assert_eq!(fill("{} of {}", &["a", "b"]), "a of b");
        assert_eq!(fill("no place", &["a"]), "no place");
        assert_eq!(fill("{} and {}", &["a"]), "a and ");
    }

    /// Every text of every lang file, by language code.
    fn files() -> Vec<(&'static str, HashMap<String, String>)> {
        FILES
            .iter()
            .map(|(code, text)| {
                let texts: HashMap<String, String> =
                    ron::from_str(text).unwrap_or_else(|error| panic!("lang/{code}.ron: {error}"));
                (*code, texts)
            })
            .collect()
    }

    #[test]
    fn every_language_has_its_file_and_every_file_its_language() {
        for language in Language::ALL {
            assert!(
                FILES.iter().any(|(code, _)| *code == language.code()),
                "no lang/{}.ron",
                language.code()
            );
        }
        for (code, _) in FILES {
            assert!(
                Language::ALL.iter().any(|l| l.code() == *code),
                "lang/{code}.ron has no language"
            );
        }
    }

    #[test]
    fn english_has_every_text_and_no_file_has_a_text_the_launcher_does_not_show() {
        let english = file("en");
        for key in KEYS {
            assert!(english.contains_key(*key), "lang/en.ron lacks {key}");
        }
        for (code, texts) in files() {
            for key in texts.keys() {
                assert!(
                    KEYS.contains(&key.as_str()),
                    "lang/{code}.ron: {key} is no text"
                );
            }
        }
    }

    #[test]
    fn a_language_without_a_text_falls_back_on_the_english_one() {
        let english = file("en");
        for language in Language::ALL {
            let own = file(language.code());
            let texts = of(language);
            for (key, text) in [
                ("play", texts.play),
                ("cancel", texts.cancel),
                ("language", texts.language),
            ] {
                let expected = own.get(key).or_else(|| english.get(key)).unwrap();
                assert_eq!(text, expected, "{} {key}", language.code());
            }
        }
    }

    #[test]
    fn all_languages_have_the_same_places_in_each_text() {
        // A text whose translation lost or gained a `{}` would show a value in the wrong place
        let english = file("en");
        for (code, texts) in files() {
            for (key, translated) in &texts {
                let Some(en) = english.get(key) else { continue };
                assert_eq!(
                    en.matches("{}").count(),
                    translated.matches("{}").count(),
                    "{code} {key}"
                );
            }
        }
    }

    #[test]
    fn no_text_is_empty_or_shouts() {
        // The interface is sober: no empty label, no exclamation mark
        for (code, texts) in files() {
            for (key, text) in &texts {
                assert!(!text.trim().is_empty(), "{code} {key}");
                assert!(!text.contains(['!', '！']), "{code} {key}: {text}");
            }
        }
    }

    #[test]
    fn a_month_list_has_its_twelve_months_in_every_language() {
        for (code, texts) in files() {
            if let Some(months) = texts.get("months") {
                assert_eq!(months.split(' ').count(), 12, "{code}"); // hygiene: twelve months a year, by definition
            }
        }
    }
}
