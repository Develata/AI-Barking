mod support;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use support::{Case, ISSUE, PAGES, exercise, png_pixels, sha256};

#[cfg(unix)]
#[test]
fn draft_review_overlaps_isolated_reviewers_and_preserves_both_results() {
    use std::os::unix::fs::PermissionsExt;
    exercise("draft-review", |c| {
        let templates = c.repo.join("templates");
        fs::create_dir(&templates).unwrap();
        fs::write(
            templates.join("style-review.md"),
            include_bytes!("../../../templates/style-review.md"),
        )
        .unwrap();
        fs::write(
            templates.join("reverse-review.md"),
            include_bytes!("../../../templates/reverse-review.md"),
        )
        .unwrap();
        fs::write(c.file("doc_0102_publish.txt"), "标题\n\nPUBLIC_BODY\n").unwrap();
        fs::write(c.file("sources/titles.md"), "| 1 | PUBLIC_TITLE |\n").unwrap();
        fs::write(c.file("sources/fact-check.md"), "INTERNAL_FACT\n").unwrap();
        let runner = c.root.join("reviewer.sh");
        fs::write(&runner, include_bytes!("fixtures/reviewer.sh")).unwrap();
        fs::set_permissions(&runner, fs::Permissions::from_mode(0o700)).unwrap();
        let env = [("BARKING_CODEX", runner.as_path())];
        let same = ["review", ISSUE, "--draft", "--executor", "gpt", "--run"];
        c.cli_env(&same, 1, &env);
        assert!(!c.root.join("reverse.started").exists() && !c.root.join("style.started").exists());
        let clock = c.root.join("tmp/barking-timing/0102.tsv");
        assert!(!clock.exists(), "a refused review is not timed");

        let draft = ["review", ISSUE, "--draft", "--executor", "claude", "--run"];
        let receipt = c.cli_env(&draft, 0, &env);
        assert!(
            !receipt.contains("BACKEND_") && !receipt.contains("COMPLETE_REPORT"),
            "{receipt}"
        );
        // Both reviewers together are one stretch of one stage.
        let log = fs::read_to_string(&clock).unwrap();
        let ticks: Vec<Vec<&str>> = log.lines().map(|l| l.split('\t').collect()).collect();
        assert_eq!(ticks.len(), 2, "{log}");
        assert_eq!(ticks[0][1..3], ["review_draft", "start"]);
        assert_eq!(ticks[1][1..3], ["review_draft", "end"]);
        let work = c.root.join("tmp/barking-review/0102");
        for mode in ["style", "reverse"] {
            let report = fs::read_to_string(work.join(format!("{mode}-report.md"))).unwrap();
            assert_eq!(report.trim(), format!("COMPLETE_REPORT_{mode}"));
            let log = fs::read_to_string(work.join(format!("{mode}-report.log"))).unwrap();
            assert!(log.contains("BACKEND_STDOUT 511") && log.contains("BACKEND_STDERR"));
            let cwd = fs::read_to_string(c.root.join(format!("{mode}.cwd"))).unwrap();
            let expected = if mode == "style" {
                work.join("style-empty")
            } else {
                c.repo.clone()
            };
            assert_eq!(
                fs::canonicalize(cwd.trim()).unwrap(),
                fs::canonicalize(expected).unwrap()
            );
        }
        let style = fs::read_to_string(c.root.join("style.input")).unwrap();
        assert!(style.contains("PUBLIC_BODY") && style.contains("PUBLIC_TITLE"));
        assert!(!style.contains("INTERNAL_FACT") && !style.contains("sources/fact-check.md"));
        let reverse = fs::read_to_string(c.root.join("reverse.input")).unwrap();
        assert!(reverse.contains("sources/fact-check.md"));
        let saved = c.read("sources/style-review.md");
        assert!(saved.contains("COMPLETE_REPORT_style"));

        fs::write(c.root.join("fail-reverse"), "").unwrap();
        let failed = c.cli_env(&draft, 1, &env);
        assert!(
            failed.contains("退出码 9") && failed.contains("退出码 0"),
            "{failed}"
        );
        for mode in ["style", "reverse"] {
            assert!(work.join(format!("{mode}-report-2.md")).is_file());
        }
        assert_eq!(c.read("sources/style-review.md"), saved);
        fs::remove_file(c.root.join("fail-reverse")).unwrap();
        fs::write(c.root.join("empty-reverse"), "").unwrap();
        let single = [
            "review",
            ISSUE,
            "--reverse",
            "--executor",
            "claude",
            "--run",
            "--brief",
        ];
        assert!(c.cli_env(&single, 1, &env).contains("报告不存在或为空"));
        // Failed runs close their stretch too.
        let log = fs::read_to_string(&clock).unwrap();
        assert_eq!(log.matches("\tstart\t").count(), 3, "{log}");
        assert_eq!(log.matches("\tend\t").count(), 3, "{log}");
    });
}

#[test]
fn visual_review_attaches_pictures_only_unless_asked() {
    exercise("visual-review", |c| {
        fs::create_dir_all(c.repo.join("templates/cards")).unwrap();
        fs::write(
            c.repo.join("templates/cards/visual-review.md"),
            include_bytes!("../../../templates/cards/visual-review.md"),
        )
        .unwrap();
        fs::write(
            c.repo.join("EDITORIAL.md"),
            "## 省流卡与批注截图\n甲\n\n## 速览\n乙\n",
        )
        .unwrap();
        let spec = "date = \"d\"\n\
            [[roundup]]\ntag = \"A\"\nmain = true\ntext = \"t\"\n\
            [[bark]]\ntag = \"A\"\npoints = [\"b\"]\n\
            [[event]]\ntag = \"A\"\nparas = [\"e\"]\n\
            [[annot]]\nout = \"x\"\npost = 1\ntitle = \"t\"\nsource = \"s\"\n\
            [[annot.note]]\nquote = \"q\"\ngloss = \"g\"\n";
        fs::write(c.file("images/cards.toml"), spec).unwrap();
        fs::create_dir(c.file("images/publish")).unwrap();
        let pictures = ["publish/00-cover.png", "publish/04-x.png", "x-raw.png"];
        let cards = [
            "publish/01-roundup.png",
            "publish/02-bark-1.png",
            "publish/03-event-1.png",
        ];
        for f in pictures.iter().chain(&cards) {
            fs::write(c.file(&format!("images/{f}")), "x").unwrap();
        }
        let visual = ["review", ISSUE, "--visual", "--reviewer", "print-only"];
        let out = c.cli(&visual, 0);
        assert!(out.contains("附图：3 张；3 张文字卡未附"), "{out}");
        assert!(pictures.iter().all(|f| out.contains(f)), "{out}");
        assert!(cards.iter().all(|f| !out.contains(f)), "{out}");
        let all = c.cli(&[&visual[..], &["--all-images"]].concat(), 0);
        assert!(all.contains("附图：6 张"), "{all}");
        assert!(cards.iter().all(|f| all.contains(f)), "{all}");
    });
}

#[test]
#[ignore = "需要真实 Chrome/Chromium；完整验收加 --include-ignored"]
fn cards_use_the_checked_document_and_recover_per_output() {
    exercise("cards", |c| {
        let templates = c.repo.join("templates/cards");
        fs::create_dir_all(&templates).unwrap();
        for name in ["tldr.html", "roundup.html"] {
            fs::write(templates.join(name), include_bytes!("fixtures/card.html")).unwrap();
        }
        fs::write(
            c.repo.join("barking.toml"),
            "[cards]\ncover = \"none\"\ntldr = true\npost_cards = []\nroundup_min = 1\n",
        )
        .unwrap();
        let spec = r#"date = "1月2日"
[[tldr]]
tag = "样张"
fact = "基线"
[[roundup]]
tag = "样张"
text = "初稿"
main = true
"#;
        let spec_path = c.file("images/cards.toml");
        fs::write(&spec_path, spec).unwrap();
        c.cli(&["card", ISSUE], 0);
        let tldr = c.file("images/publish/01-tldr.png");
        let roundup = c.file("images/publish/02-roundup.png");
        let check = |path: &std::path::Path, color: [u8; 4]| {
            let (w, h, pixels) = png_pixels(path);
            assert_eq!((w, h), (1080, 1440));
            assert_eq!(pixels[..4], color);
        };
        check(&tldr, [24, 102, 90, 255]);
        check(&roundup, [144, 78, 24, 255]);
        let original = fs::read(&tldr).unwrap();
        assert!(c.cli(&["card", ISSUE], 0).contains("跳过 2 张"));

        let revision = spec.replace("初稿", "二稿");
        fs::write(&spec_path, revision.replace("基线", "溢出")).unwrap();
        let failed = c.cli(&["card", ISSUE], 1);
        assert!(
            failed.contains("样张溢出") && failed.contains("另有 1 张已渲染"),
            "{failed}"
        );
        assert_eq!(fs::read(&tldr).unwrap(), original);
        check(&roundup, [54, 83, 138, 255]);
        fs::write(&spec_path, revision.replace("基线", "缺图")).unwrap();
        c.cli(&["card", ISSUE], 1);
        assert_eq!(fs::read(&tldr).unwrap(), original);
        fs::write(spec_path, revision).unwrap();
        let fixed = c.cli(&["card", ISSUE], 0);
        assert!(fixed.contains("已渲染 1 张，跳过 1 张"), "{fixed}");
    });
}

#[test]
fn fetch_archives_the_response_and_digest_cites_the_right_line() {
    exercise("archive", |c| {
        let url = c.site.url("article.html");
        let denied = c.site.url("unavailable.html");
        fs::write(
            c.repo.join("fetch.tsv"),
            format!("article\t{url}\ndenied\t{denied}\n"),
        )
        .unwrap();
        let output = c.cli(
            &["fetch", ISSUE, "a", "fetch.tsv", "--digest", "Orchid;兰花"],
            0,
        );
        assert!(output.contains("ok 1，blocked 1，failed 0"), "{output}");
        let log = c.jsonl("sources/a-fetch-log.jsonl");
        assert_eq!(log.len(), 2);
        for (name, page, code, result) in [
            ("article", PAGES[0].1, 200, "ok"),
            ("denied", PAGES[2].1, 403, "blocked"),
        ] {
            let row = log.iter().find(|r| r["name"] == name).unwrap();
            assert_eq!(row["result"], result);
            assert_eq!(row["status"], code);
            assert_eq!(row["sha256"], sha256(page));
            assert_eq!(
                fs::read(c.file(&format!("sources/a-{name}.html"))).unwrap(),
                page
            );
        }
        assert!(!c.file("sources/a-denied.txt").exists());
        let text = c.read("sources/a-article.txt");
        assert!(text.contains("样品实验室公告") && text.contains("A & B"));
        assert!(!text.contains("SCRIPT_ONLY_MARKER"));
        let n = text.lines().position(|l| l.contains("Orchid")).unwrap() + 1;
        let digest = c.read("sources/a-digest.md");
        assert!(digest.contains("a-article.txt") && digest.contains("blocked"));
        assert!(
            digest
                .lines()
                .any(|l| l.trim().starts_with(&format!("- {n}：")) && l.contains("Orchid"))
        );
        let brief = c.cli(&["digest", ISSUE, "a", "Orchid;兰花", "--brief"], 0);
        assert!(brief.contains("a-digest.md") && !brief.contains("24 devices"));
        c.cli(
            &[
                "html2txt",
                &format!("{ISSUE}/sources/a-article.html"),
                "converted.txt",
            ],
            0,
        );
        assert_eq!(
            fs::read_to_string(c.repo.join("converted.txt")).unwrap(),
            text
        );
    });
}

fn write_shots(c: &Case, page: &str, items: &[(&str, &str, u32)]) {
    let url = c.site.url(page);
    let shots: Vec<Value> = items.iter().map(|(out, find, skip)| {
        json!({"url": url, "find": find, "out": out, "height": 480, "skip": skip})
    }).collect();
    fs::write(
        c.repo.join("shots.toml"),
        toml::to_string(&json!({"shot": shots})).unwrap(),
    )
    .unwrap();
}

fn batch(c: &mut Case, sheet: &str, expected: i32) -> String {
    c.cli(
        &["shot", ISSUE, "a", "batch", "shots.toml", sheet],
        expected,
    )
}

#[test]
fn private_manifest_is_rejected_before_capture() {
    exercise("manifest", |c| {
        write_shots(c, "article.html", &[("private.png", "Release Orchid", 0)]);
        let manifest = c.repo.join("shots.toml");
        let public = fs::read_to_string(&manifest).unwrap();
        fs::write(
            manifest,
            format!("# old https://fixture.invalid/page?token=acceptance-private\n{public}"),
        )
        .unwrap();
        let out = batch(c, "sheet.png", 1);
        assert!(out.contains("库外临时清单") && !out.contains("acceptance-private"));
        for path in [
            "images/private.png",
            "sources/text-layer/private.tsv",
            "sources/a-shots-log.jsonl",
        ] {
            assert!(!c.file(path).exists(), "{path}");
        }
        assert!(!c.repo.join("sheet.png").exists());
    });
}

const GREEN: [u8; 4] = [0xc3, 0xea, 0xce, 255];
const OCHRE: [u8; 4] = [0xf4, 0xd7, 0xa3, 255];

fn assert_layer(c: &Case, stem: &str, quote: &str, color: [u8; 4]) {
    let (width, height, pixels) = png_pixels(&c.file(&format!("images/{stem}.png")));
    assert!(
        pixels.as_chunks::<4>().0.contains(&color),
        "{stem} missing fixture background"
    );
    let mut hash = Sha256::new();
    hash.update(width.to_le_bytes());
    hash.update(height.to_le_bytes());
    hash.update(pixels);
    let layer = c.read(&format!("sources/text-layer/{stem}.tsv"));
    let mut lines = layer.lines();
    assert_eq!(lines.next(), Some("# barking text layer 1"));
    assert_eq!(
        lines.next().unwrap(),
        format!("pixels\t{width}\t{height}\t{:x}", hash.finalize())
    );
    assert!(lines.next().unwrap().starts_with("source\t"));
    let mut words = Vec::new();
    for row in lines {
        let cells: Vec<_> = row.splitn(8, '\t').collect();
        assert_eq!(cells.len(), 8);
        let coords: Vec<u32> = cells[..4].iter().map(|v| v.parse().unwrap()).collect();
        let (left, top, right, bottom) = (coords[0], coords[1], coords[2], coords[3]);
        assert!(
            left < right && right <= width && top < bottom && bottom <= height,
            "{row}"
        );
        words.push(cells[7]);
    }
    assert!(words.join(" ").contains(quote), "{stem}: {words:?}");
}

#[test]
#[ignore = "需要真实 Chrome/Chromium；完整验收加 --include-ignored"]
fn two_crops_share_one_snapshot_and_the_sheet_contains_both() {
    exercise("crops", |c| {
        write_shots(
            c,
            "article.html",
            &[
                ("release.png", "实测样本：Release Orchid", 0),
                ("rate.png", "110 Mb/s", 0),
            ],
        );
        batch(c, "sheet.png", 0);
        assert_layer(c, "release", "Release Orchid covers 24 devices.", GREEN);
        assert_layer(c, "rate", "Throughput 110 Mb/s", OCHRE);
        let (_, _, pixels) = png_pixels(&c.repo.join("sheet.png"));
        for color in [GREEN, OCHRE] {
            assert!(
                pixels.as_chunks::<4>().0.contains(&color),
                "contact sheet missing {color:?}"
            );
        }
        let logs = c.jsonl("sources/a-shots-log.jsonl");
        let pages: Vec<_> = logs.iter().filter(|r| r["action"] == "page").collect();
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0]["url"], c.site.url("article.html"));
        let crops: Vec<_> = logs.iter().filter(|r| r["action"] == "block").collect();
        assert_eq!(crops.len(), 2);
        for (r, file) in crops.iter().zip(["release.png", "rate.png"]) {
            assert_eq!(r["file"], file);
            assert_eq!(r["name"], pages[0]["name"]);
        }
        let previous = fs::read(c.file("images/release.png")).unwrap();
        batch(c, "second-sheet.png", 1);
        assert_eq!(previous, fs::read(c.file("images/release.png")).unwrap());
        assert_eq!(logs, c.jsonl("sources/a-shots-log.jsonl"));
        assert!(!c.repo.join("second-sheet.png").exists());

        let rate = format!("{ISSUE}/images/rate.png");
        let release = format!("{ISSUE}/images/release.png");
        c.cli(
            &[
                "sheet",
                "vertical.png",
                &rate,
                &release,
                "--cols",
                "1",
                "--width",
                "500",
            ],
            0,
        );
        let (width, _, pixels) = png_pixels(&c.repo.join("vertical.png"));
        assert_eq!(width, 500);
        let first_pixel = |color| {
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .position(|p| *p == color)
                .unwrap()
        };
        assert!(
            first_pixel(OCHRE) < first_pixel(GREEN),
            "single column must follow input order"
        );
    });
}

#[test]
#[ignore = "需要真实 Chrome/Chromium；完整验收加 --include-ignored"]
fn partial_batch_rejects_bad_evidence_and_recovers_after_scrolling() {
    exercise("visibility", |c| {
        let rejected = [
            ("ambiguous.png", "Repeated estimate", "多个块"),
            ("hidden.png", "Hidden appendix", "无命中"),
            ("alt.png", "Metadata caption", "无命中"),
            ("covered.png", "Covered finding", "浮层"),
            ("clipped.png", "Boundary headline", "截断"),
            ("unit.png", "110 MB/s", "无命中"),
            ("suffix.png", "10 Mb/s", "无命中"),
            ("absent.png", "Unreported total", "无命中"),
        ];
        let mut shots: Vec<_> = rejected
            .iter()
            .map(|&(out, find, _)| (out, find, 0))
            .collect();
        shots.extend([
            ("first.png", "Correction confirmed", 0),
            ("scrolled.png", "Follow-up measurement", 690),
        ]);
        write_shots(c, "visibility.html", &shots);
        let output = batch(c, "partial.png", 1);
        for (file, _, reason) in rejected {
            assert!(
                output
                    .lines()
                    .any(|l| l.starts_with(file) && l.contains(reason)),
                "{file}: {output}"
            );
            assert!(!c.file(&format!("images/{file}")).exists());
            let layer = c
                .file(&format!("sources/text-layer/{file}"))
                .with_extension("tsv");
            assert!(!layer.exists());
        }
        let logs = c.jsonl("sources/a-shots-log.jsonl");
        let pages: Vec<_> = logs.iter().filter(|r| r["action"] == "page").collect();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0]["scroll_y"].as_f64(), Some(0.0));
        assert!(pages[1]["scroll_y"].as_f64().unwrap() > 0.0);
        let files: Vec<_> = logs
            .iter()
            .filter(|r| r["action"] == "block")
            .map(|r| r["file"].as_str().unwrap())
            .collect();
        assert_eq!(files, ["first.png", "scrolled.png"]);
        for name in ["first", "scrolled"] {
            assert!(c.file(&format!("images/{name}.png")).is_file());
            assert!(c.file(&format!("sources/text-layer/{name}.tsv")).is_file());
        }
        png_pixels(&c.repo.join("partial.png"));

        // A human can resolve the ambiguity on the captured page without fetching it again.
        let page = pages[0]["name"].as_str().unwrap();
        let listing = c.cli(
            &[
                "shot",
                ISSUE,
                "a",
                "blocks",
                page,
                "--find",
                "Repeated estimate",
            ],
            0,
        );
        let hits: Vec<_> = listing
            .lines()
            .filter(|line| line.starts_with('#'))
            .collect();
        assert_eq!(hits.len(), 2, "{listing}");
        let second = hits
            .iter()
            .find(|line| line.contains("second cohort"))
            .unwrap();
        let id = second
            .trim_start_matches('#')
            .split_ascii_whitespace()
            .next()
            .unwrap();
        c.cli(&["shot", ISSUE, "a", "block", page, "second.png", id], 0);
        assert_layer(
            c,
            "second",
            "Repeated estimate for the second cohort.",
            [0xea, 0xd8, 0xed, 255],
        );
    });
}
