//! Layered configuration for one repository.
//!
//! Two kinds of setting, kept apart on purpose:
//!
//! * **Machine keys** (program paths, credentials, the executor family, the
//!   OpenList root …) resolve, highest first: command-line flag (handled by
//!   the caller) > process environment > the repo's `.env` > `[machine]` in
//!   `barking.toml` > the caller's built-in default.
//! * **Editorial rules** (`[lint]`, `[cards]`, … added as they are lifted out
//!   of the code) live only in `barking.toml`, which is committed. Neither the
//!   environment nor `.env` can override them, so an unattended run on any
//!   machine applies the rules the repository was reviewed with.
//!
//! A repository without `barking.toml` gets the built-in defaults, which are
//! AI-Barking's own behaviour.
//!
//! Keys are named as in the environment (`BARKING_CHROME`, `OPENLIST_ROOT`).
//! With `[app] env_prefix = "RADAR"`, a `BARKING_X` key is looked up as
//! `RADAR_X` first and `BARKING_X` second, in each layer.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde::Deserialize;

pub const FILE: &str = "barking.toml";
const DEFAULT_NAME: &str = "barking";
const DEFAULT_PREFIX: &str = "BARKING";
const DEFAULT_TEMPLATES: &str = "templates";
/// Every machine key a command reads. `[machine]` accepts these and, with
/// `[app] env_prefix`, their prefixed forms; anything else is a typo.
pub const MACHINE_KEYS: [&str; 17] = [
    "BARKING_CHROME",
    "BARKING_CLAUDE",
    "BARKING_CLAUDE_MODEL",
    "BARKING_CODEX",
    "BARKING_CODEX_MODEL",
    "BARKING_EXECUTOR",
    "BARKING_IDENTITY_ALLOW",
    "BARKING_IDENTITY_HANDLES",
    "BARKING_IDENTITY_PATTERNS",
    "BARKING_POPPLER",
    "BARKING_WSL_CODEX",
    "BARKING_WSL_DISTRO",
    "OPENLIST_ACCOUNT_BASE_PATH",
    "OPENLIST_PASSWORD",
    "OPENLIST_ROOT",
    "OPENLIST_URL",
    "OPENLIST_USERNAME",
];

#[derive(Deserialize, Default, Debug)]
#[serde(deny_unknown_fields)]
struct FileConfig {
    #[serde(default)]
    app: AppSection,
    #[serde(default)]
    templates: TemplatesSection,
    /// Per-repository defaults for machine keys (lowest layer but one).
    #[serde(default)]
    machine: BTreeMap<String, String>,
    /// Editorial rules of `barking lint` (never overridden by env or `.env`).
    #[serde(default)]
    lint: LintRules,
    /// Which cards `barking card` makes (never overridden by env or `.env`).
    #[serde(default)]
    cards: CardRules,
    /// Where originals are archived and what counts as backed up.
    #[serde(default)]
    offsite: OffsiteRules,
    /// Which checks `publish-check` runs and what `scan-rows` does.
    #[serde(default)]
    publish: PublishRules,
    #[serde(default)]
    review: ReviewRules,
    /// How long each stage of an issue may take.
    #[serde(default)]
    timing: TimingRules,
}

/// `[timing]`: active minutes per stage (`barking timing`). Stages overlap, so
/// they add up to more than `total`. Going over is shown, never enforced.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct TimingRules {
    /// The whole issue, overlapping stages counted once.
    pub total: u32,
    pub plan: u32,
    /// Evidence groups run in parallel: the target, when to chase the
    /// outstanding ones, and when to take what there is.
    pub evidence: u32,
    pub evidence_warn: u32,
    pub evidence_cap: u32,
    pub draft: u32,
    pub review_draft: u32,
    pub visual_build: u32,
    pub review_visual: u32,
    pub ship: u32,
}

impl Default for TimingRules {
    fn default() -> Self {
        TimingRules {
            total: 30,
            plan: 3,
            evidence: 8,
            evidence_warn: 15,
            evidence_cap: 20,
            draft: 6,
            review_draft: 6,
            visual_build: 4,
            review_visual: 4,
            ship: 3,
        }
    }
}

impl TimingRules {
    fn check(&self) -> Result<(), &'static str> {
        if !(self.evidence <= self.evidence_warn && self.evidence_warn <= self.evidence_cap) {
            Err("须满足 evidence ≤ evidence_warn ≤ evidence_cap")
        } else {
            Ok(())
        }
    }
}

/// `[offsite]`: all off by default (AI-Barking). These are rules, not machine
/// keys: neither the environment nor `.env` can loosen them.
#[derive(Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct OffsiteRules {
    /// The only archive directory uploads may go to. When set, `OPENLIST_ROOT`
    /// must equal it, the server must be HTTPS and must not redirect, and the
    /// account's base path is checked (`OPENLIST_ACCOUNT_BASE_PATH`).
    pub pinned_root: String,
    /// Directory names that must not appear in the account's base path
    /// (compared without ASCII case): other projects' archives.
    pub foreign_dirs: Vec<String>,
    /// `offsite.tsv` is written only after a verified upload; a listing writes
    /// `offsite-local.tsv` instead, and a file whose fingerprint changed since
    /// the last verified upload is sent again.
    pub verified_manifest: bool,
    /// Archive only images under `images/` and images, documents, pages and
    /// media under `sources/`; refuse symlinks, and do not send the publish
    /// text along.
    pub materials_only: bool,
}

impl OffsiteRules {
    fn check(&self) -> Result<(), &'static str> {
        let root = &self.pinned_root;
        if !root.is_empty() && !is_plain_path(root) {
            Err("pinned_root 须以 / 开头、不以 / 结尾，且不含空段、.、..、反斜杠或控制字符")
        } else if root.is_empty() && !self.foreign_dirs.is_empty() {
            Err("foreign_dirs 只用于设了 pinned_root 的仓库")
        } else {
            Ok(())
        }
    }
}

/// An OpenList path that means what it says: `/`-separated plain segments.
/// The server reads a backslash as a separator and folds `.` and `..`.
pub(crate) fn is_plain_path(path: &str) -> bool {
    path.strip_prefix('/').is_some_and(|s| {
        !s.chars().any(|c| c.is_control() || c == '\\')
            && s.split('/')
                .all(|part| !part.is_empty() && part != "." && part != "..")
    })
}

/// `[publish]`.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct PublishRules {
    /// `publish-check` steps, run in this order, stopping at the first failure.
    pub steps: Vec<PublishStep>,
    pub scan_rows: ScanRows,
}

impl Default for PublishRules {
    fn default() -> Self {
        use PublishStep as S;
        PublishRules {
            steps: vec![
                S::Lint,
                S::Markers,
                S::Oxipng,
                S::Offsite,
                S::Size,
                S::Identity,
                S::Secrets,
            ],
            scan_rows: ScanRows::Tables,
        }
    }
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PublishStep {
    Lint,
    Markers,
    Oxipng,
    Offsite,
    Size,
    Identity,
    Secrets,
    /// Card config, title length, a non-empty fact-check, readable screenshot
    /// bases, 1080×1440 outputs and nothing else in `images/publish/`.
    Outputs,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScanRows {
    /// Write the issue index and daily-scan.md rows.
    Tables,
    /// Only print the 速览 entries as a de-duplication index.
    Print,
}

/// `[review]`.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct ReviewRules {
    /// EDITORIAL.md sections quoted into the visual-review prompt.
    pub visual_sections: Vec<String>,
}

impl Default for ReviewRules {
    fn default() -> Self {
        ReviewRules {
            visual_sections: crate::review::VISUAL_RULE_SECTIONS
                .map(String::from)
                .to_vec(),
        }
    }
}

/// `[cards]`: which images an issue is made of and how `barking card` fills
/// them. Every field defaults to AI-Barking's layout. The dated history
/// (flat `images/` before 1029, the wide cover through 1204) stays in
/// `card.rs` and applies by issue number on top of this.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct CardRules {
    pub cover: Cover,
    /// 省流卡. Unless `barking.toml` writes the key, the issue's date decides
    /// (off from [`crate::card::BARK_FIRST_FROM`]); see [`CardRules::dated`].
    pub tldr: bool,
    /// 速览聚合图.
    pub roundup: bool,
    /// 速览 entry bounds; without `roundup_min` the floor follows the issue's
    /// date (AI-Barking: 5, then 7).
    pub roundup_min: Option<usize>,
    pub roundup_max: usize,
    /// The cards of each main post, in upload order. Unless `barking.toml`
    /// writes the key, the issue's date decides, like `tldr`.
    pub post_cards: Vec<PostCard>,
    /// What `[[annot]] post` counts.
    pub annot_post: AnnotPost,
    /// Screenshots each 速览 entry needs, `[min, max]`
    /// (`annot_post = "roundup"` only).
    pub entry_pages: Option<[usize; 2]>,
    /// Whether a note may have neither `quote` nor `rects` (nothing is
    /// highlighted for it).
    pub gloss_only: bool,
    /// CSS inserted at `{{THEME}}` in the card templates, relative to the
    /// template directory; empty for none.
    pub theme: String,
    /// Markup of one 速览 row, relative to the template directory; empty for
    /// the built-in AI-Barking row.
    pub roundup_item: String,
    /// The layout of [`crate::card::BARK_FIRST_FROM`] on, with the checks that
    /// came with it. Not a key: [`CardRules::dated`] sets it from the issue's
    /// date.
    #[serde(skip)]
    pub bark_first: bool,
    /// The 速览聚合图 closes a main post's upload set instead of opening it
    /// (1218–1220 only). Not a key, like `bark_first`.
    #[serde(skip)]
    pub roundup_last: bool,
    /// `barking review --visual` attaches only the images a text check cannot
    /// cover (covers, annotated screenshots and their bases). Not a key, like
    /// `bark_first`.
    #[serde(skip)]
    pub slim_review: bool,
    /// Which dated keys `barking.toml` wrote itself: those hold for every
    /// issue. [`Config::load`] fills it in.
    #[serde(skip)]
    pub(crate) written: WrittenKeys,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct WrittenKeys {
    tldr: bool,
    post_cards: bool,
}

impl Default for CardRules {
    fn default() -> Self {
        CardRules {
            cover: Cover::Picked,
            tldr: true,
            roundup: true,
            roundup_min: None,
            roundup_max: crate::card::ROUNDUP_MAX,
            post_cards: vec![PostCard::Event, PostCard::Bark],
            annot_post: AnnotPost::Main,
            entry_pages: None,
            gloss_only: false,
            theme: String::new(),
            roundup_item: String::new(),
            bark_first: false,
            roundup_last: false,
            slim_review: false,
            written: WrittenKeys::default(),
        }
    }
}

impl CardRules {
    /// These rules as they apply to one issue (by `card::issue_key`). The
    /// defaults describe the layout before [`crate::card::BARK_FIRST_FROM`];
    /// from there on a main post's images open with its 吠点卡: no 省流卡, 吠点卡
    /// before 事件卡, 速览聚合图 last (from [`crate::card::ROUNDUP_FIRST_FROM`]
    /// right after the cover again). Both `barking card` and `barking lint` go
    /// through here, so they cannot disagree. One page per news item
    /// (`annot_post = "roundup"`) has no main post to lead with and keeps its
    /// order.
    pub fn dated(mut self, key: Option<u32>) -> CardRules {
        if !crate::card::bark_first_era(key) || self.annot_post == AnnotPost::Roundup {
            return self;
        }
        if !self.written.tldr {
            self.tldr = false;
        }
        if !self.written.post_cards {
            self.post_cards = vec![PostCard::Bark, PostCard::Event];
        }
        self.bark_first = true;
        self.roundup_last = !crate::card::roundup_first_era(key);
        self.slim_review = true;
        self
    }

    /// Combinations that have no meaning, which a silent default would hide.
    fn check(&self) -> Result<(), &'static str> {
        let dup =
            (self.post_cards.iter().enumerate()).any(|(i, c)| self.post_cards[..i].contains(c));
        let by_entry = self.annot_post == AnnotPost::Roundup;
        if dup {
            Err("post_cards 里有重复的卡种")
        } else if !self.roundup && !self.post_cards.is_empty() {
            Err("roundup = false 时 post_cards 须为 []（事件卡、吠点卡的小标题取自速览）")
        } else if by_entry && !(self.roundup && self.post_cards.is_empty()) {
            Err("annot_post = \"roundup\" 需要 roundup = true 且 post_cards = []")
        } else if self.entry_pages.is_some() && !by_entry {
            Err("entry_pages 只用于 annot_post = \"roundup\"")
        } else if self.entry_pages.is_some_and(|[lo, hi]| lo > hi) {
            Err("entry_pages 写 [最少, 最多]")
        } else if self.roundup_min.is_some_and(|m| m > self.roundup_max) {
            Err("roundup_min 大于 roundup_max")
        } else {
            Ok(())
        }
    }
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Cover {
    /// A main post's cover is generated and copied in; a 速览专帖 renders it
    /// from the template.
    Picked,
    None,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PostCard {
    Event,
    Bark,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AnnotPost {
    /// The main post (省流卡 order).
    Main,
    /// The 速览 entry: one screenshot page per news item, no main posts.
    Roundup,
}

/// `[lint]`: the publish-text rules. Every field defaults to AI-Barking's
/// rule (EDITORIAL.md), so a repository only lists what differs. An empty
/// `opening`, `slogan` or `tldr_prefix` means that line is not required;
/// `total_max = 0` means no length cap.
#[derive(Deserialize, Debug, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct LintRules {
    pub title_max: usize,
    pub total_max: usize,
    pub opening: String,
    pub slogan: String,
    pub tldr_prefix: String,
    pub banned: Vec<String>,
    pub placeholders: Vec<String>,
    /// EDITORIAL.md 标题 / 文风 warnings (brand casing, wire words, hedges).
    pub style: bool,
    /// At most `bark_max` points per “吠点：” section.
    pub bark_points: bool,
    pub bark_max: usize,
    /// A `封面抽签：` line in `images/README.md` (`barking cover-draw`).
    pub cover_ledger: bool,
    /// Platforms unreachable from mainland China are not named.
    pub blocked_platforms: bool,
    /// Numbers in the text should appear in `sources/fact-check.md`.
    pub numbers_in_fact_check: bool,
    /// `sources/fact-check.md` records a “视觉复核”.
    pub visual_review_record: bool,
}

impl Default for LintRules {
    fn default() -> Self {
        use crate::lint as l;
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
        LintRules {
            title_max: l::TITLE_MAX,
            total_max: l::TOTAL_MAX,
            opening: l::OPENING.into(),
            slogan: l::SLOGAN.into(),
            tldr_prefix: l::TLDR_PREFIX.into(),
            banned: own(&l::BANNED),
            placeholders: own(&l::PLACEHOLDERS),
            style: true,
            bark_points: true,
            bark_max: l::BARK_MAX,
            cover_ledger: true,
            blocked_platforms: true,
            numbers_in_fact_check: true,
            visual_review_record: true,
        }
    }
}

#[derive(Deserialize, Default, Debug)]
#[serde(deny_unknown_fields)]
struct AppSection {
    /// Program name shown in help and used for temporary directories.
    name: Option<String>,
    /// Prefix of this repository's environment keys (`RADAR` → `RADAR_CHROME`).
    env_prefix: Option<String>,
}

#[derive(Deserialize, Default, Debug)]
#[serde(deny_unknown_fields)]
struct TemplatesSection {
    /// Template directory, relative to the repository root.
    dir: Option<String>,
}

/// Where a machine key's value came from (for `doctor`; values are never shown).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Env,
    DotEnv,
    File,
}

impl Layer {
    pub fn label(self) -> &'static str {
        match self {
            Layer::Env => "环境变量",
            Layer::DotEnv => ".env",
            Layer::File => FILE,
        }
    }
}

#[derive(Debug)]
pub struct Config {
    root: PathBuf,
    name: String,
    prefix: String,
    templates: PathBuf,
    machine: BTreeMap<String, String>,
    dotenv: HashMap<String, String>,
    lint: LintRules,
    cards: CardRules,
    offsite: OffsiteRules,
    publish: PublishRules,
    review: ReviewRules,
    timing: TimingRules,
    /// Set when the committed `barking.toml` is not the one being read.
    drift: Option<String>,
}

impl Config {
    /// Reads `barking.toml` and `.env` under `root`. A malformed
    /// `barking.toml` is an error (a typo must not silently fall back to
    /// AI-Barking's rules); a missing one means the defaults.
    pub fn load(root: &Path) -> Result<Config, String> {
        let path = root.join(FILE);
        // Only a plain file: a link could make the rules (and a parse error,
        // which quotes the offending line) come from outside the repository.
        if path.symlink_metadata().is_ok_and(|m| !m.is_file()) {
            return Err(format!(
                "{}：{FILE} 须为普通文件，不能是链接或目录",
                root.display()
            ));
        }
        let mut written = WrittenKeys::default();
        let mut file: FileConfig = match fs::read_to_string(&path) {
            Ok(text) => {
                let fail = |e: toml::de::Error| format!("{}: {e}", path.display());
                let table: toml::Table = toml::from_str(&text).map_err(fail)?;
                let has = |k: &str| table.get("cards").and_then(|c| c.get(k)).is_some();
                written.tldr = has("tldr");
                written.post_cards = has("post_cards");
                toml::from_str(&text).map_err(fail)?
            }
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound && path.symlink_metadata().is_err() =>
            {
                FileConfig::default()
            }
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        file.cards.written = written;
        let name = nonempty(file.app.name).unwrap_or_else(|| DEFAULT_NAME.into());
        let prefix = nonempty(file.app.env_prefix).unwrap_or_else(|| DEFAULT_PREFIX.into());
        if !prefix
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        {
            return Err(format!(
                "{}: [app] env_prefix 只能用大写字母、数字与下划线",
                path.display()
            ));
        }
        // The name becomes part of temporary directories that some commands
        // remove recursively.
        if !is_one_component(&name) {
            return Err(format!(
                "{}: [app] name 须是单个普通目录名（不含路径分隔符，也不是 . 或 ..）",
                path.display()
            ));
        }
        let templates = nonempty(file.templates.dir).unwrap_or_else(|| DEFAULT_TEMPLATES.into());
        if !stays_below(&templates) {
            return Err(format!(
                "{}: [templates] dir 须是仓库内的相对路径",
                path.display()
            ));
        }
        let templates = root.join(templates);
        let known: Vec<String> = MACHINE_KEYS
            .iter()
            .flat_map(|k| aliases(&prefix, k))
            .collect();
        if let Some(bad) = file.machine.keys().find(|k| !known.contains(k)) {
            return Err(format!(
                "{}: [machine] 不认识键 {bad}；可用：{}",
                path.display(),
                known.join("、")
            ));
        }
        file.cards
            .check()
            .map_err(|e| format!("{}: [cards] {e}", path.display()))?;
        file.offsite
            .check()
            .map_err(|e| format!("{}: [offsite] {e}", path.display()))?;
        file.timing
            .check()
            .map_err(|e| format!("{}: [timing] {e}", path.display()))?;
        let steps = &file.publish.steps;
        if steps.is_empty()
            || steps
                .iter()
                .enumerate()
                .any(|(i, s)| steps[..i].contains(s))
        {
            return Err(format!(
                "{}: [publish] steps 不能为空或重复",
                path.display()
            ));
        }
        // That step writes `offsite.tsv` before anything is uploaded.
        if file.offsite.verified_manifest && steps.contains(&PublishStep::Offsite) {
            return Err(format!(
                "{}: [offsite] verified_manifest 与 [publish] steps 里的 \"offsite\" 冲突",
                path.display()
            ));
        }
        // Absent is the normal case; anything else must not pass for "empty".
        // The error carries no file content.
        let dotenv_path = root.join(".env");
        let dotenv = match fs::read_to_string(&dotenv_path) {
            Ok(text) => parse_dotenv(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => HashMap::new(),
            Err(e) => return Err(format!("{}: {e}", dotenv_path.display())),
        };
        Ok(Config {
            root: root.to_path_buf(),
            name,
            prefix,
            templates,
            machine: file.machine,
            lint: file.lint,
            cards: file.cards,
            offsite: file.offsite,
            publish: file.publish,
            review: file.review,
            timing: file.timing,
            dotenv,
            drift: policy_drift(root)?,
        })
    }

    /// `[lint]` rules (defaults: AI-Barking's).
    pub fn lint(&self) -> &LintRules {
        &self.lint
    }

    /// `[cards]` layout (default: AI-Barking's), before the issue's date is
    /// applied ([`CardRules::dated`]).
    pub fn cards(&self) -> &CardRules {
        &self.cards
    }

    /// `[offsite]` rules (default: none).
    pub fn offsite(&self) -> &OffsiteRules {
        &self.offsite
    }

    /// `[publish]` rules (default: AI-Barking's seven steps).
    pub fn publish(&self) -> &PublishRules {
        &self.publish
    }

    /// `[review]` rules (default: AI-Barking's).
    pub fn review(&self) -> &ReviewRules {
        &self.review
    }

    /// `[timing]` limits (default: AI-Barking's 30-minute issue).
    pub fn timing(&self) -> &TimingRules {
        &self.timing
    }

    /// Program name, for help text and temporary directories.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `$TMPDIR/<name>-<what>`.
    pub fn scratch(&self, what: &str) -> PathBuf {
        std::env::temp_dir().join(format!("{}-{what}", self.name))
    }

    /// The names a key is looked up under, in order.
    fn aliases(&self, key: &str) -> Vec<String> {
        aliases(&self.prefix, key)
    }

    /// A machine key's value and its layer; empty values count as unset.
    pub fn lookup(&self, key: &str) -> Option<(String, Layer)> {
        let names = self.aliases(key);
        let env = names
            .iter()
            .find_map(|n| std::env::var(n).ok().filter(|v| !v.trim().is_empty()));
        if let Some(v) = env {
            return Some((v, Layer::Env));
        }
        let dot = names
            .iter()
            .find_map(|n| self.dotenv.get(n).filter(|v| !v.trim().is_empty()).cloned());
        if let Some(v) = dot {
            return Some((v, Layer::DotEnv));
        }
        names
            .iter()
            .find_map(|n| {
                self.machine
                    .get(n)
                    .filter(|v| !v.trim().is_empty())
                    .cloned()
            })
            .map(|v| (v, Layer::File))
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.lookup(key).map(|(v, _)| v)
    }

    /// A template file's text, relative to the template directory, bytes as
    /// checked out (callers that want LF fold it themselves). It must resolve
    /// inside the repository.
    pub fn template(&self, rel: &str) -> Result<String, String> {
        let path = self.templates.join(rel);
        let fail = |why: String| {
            format!(
                "模板 {}: {why}（模板目录由 {FILE} 的 [templates] dir 指定）",
                path.display()
            )
        };
        if !stays_below(rel) {
            return Err(fail("须是模板目录内的相对路径".into()));
        }
        let real = path.canonicalize().map_err(|e| fail(e.to_string()))?;
        let root = self.root.canonicalize().map_err(|e| fail(e.to_string()))?;
        if !real.starts_with(&root) {
            return Err(fail("指向仓库之外".into()));
        }
        fs::read_to_string(&real).map_err(|e| fail(e.to_string()))
    }
}

fn aliases(prefix: &str, key: &str) -> Vec<String> {
    match key.strip_prefix("BARKING_") {
        Some(rest) if prefix != DEFAULT_PREFIX => {
            vec![format!("{prefix}_{rest}"), key.to_string()]
        }
        _ => vec![key.to_string()],
    }
}

/// Relative, and no step leads upwards.
fn stays_below(path: &str) -> bool {
    use std::path::Component;
    Path::new(path)
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn is_one_component(name: &str) -> bool {
    use std::path::Component;
    let mut parts = Path::new(name).components();
    matches!((parts.next(), parts.next()), (Some(Component::Normal(p)), None) if p == name)
        && !name.contains('\\')
}

fn nonempty(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// `KEY=VALUE` lines; `#` comments, blank lines and an optional leading
/// `export ` are skipped; one pair of matching surrounding quotes (`"` or `'`)
/// is stripped. No `$VAR` expansion and nothing is executed.
pub fn parse_dotenv(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') {
                return None;
            }
            let l = l.strip_prefix("export ").unwrap_or(l);
            let (k, v) = l.split_once('=')?;
            Some((k.trim().to_string(), unquote(v.trim()).to_string()))
        })
        .collect()
}

/// Strips one pair of matching surrounding quotes; no escape processing.
fn unquote(v: &str) -> &str {
    ['"', '\'']
        .into_iter()
        .find_map(|q| v.strip_prefix(q)?.strip_suffix(q))
        .unwrap_or(v)
}

/// The repository root: the nearest ancestor of `dir` that is a git work tree
/// (`.git`, a file in linked worktrees) and holds `barking.toml` or
/// `EDITORIAL.md`, so a stray `barking.toml` deeper down cannot swap the
/// rules. Outside any git work tree (tests, scratch copies) the nearest
/// ancestor holding either file.
///
/// `Ok(None)` means `dir` is in no content repository. `Err` is a repository
/// that cannot be trusted (a `.git` that leads nowhere), which callers must
/// not treat as "outside".
pub fn locate(dir: &Path) -> Result<Option<PathBuf>, String> {
    let abs = std::path::absolute(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut work_trees = Vec::new();
    for p in abs.ancestors() {
        if p.join(".git").symlink_metadata().is_ok() {
            check_git_marker(p)?;
            work_trees.push(p);
        }
    }
    // A dangling or odd `barking.toml` still marks the root; loading it fails.
    let marked =
        |p: &Path| p.join(FILE).symlink_metadata().is_ok() || p.join("EDITORIAL.md").is_file();
    let found = if work_trees.is_empty() {
        abs.ancestors().find(|p| marked(p))
    } else {
        work_trees.into_iter().find(|p| marked(p))
    };
    Ok(found.map(Path::to_path_buf))
}

/// `<p>/.git` is a git directory, or a file naming one.
fn check_git_marker(p: &Path) -> Result<(), String> {
    let marker = p.join(".git");
    let valid = if marker.is_dir() {
        marker.join("HEAD").is_file()
    } else {
        // A gitfile (linked worktree, submodule): let git itself resolve it,
        // so a directory that merely holds a `HEAD` file does not pass.
        std::process::Command::new("git")
            .arg("rev-parse")
            .arg("--resolve-git-dir")
            .arg(&marker)
            .current_dir(p)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .is_ok_and(|o| o.status.success())
    };
    if valid {
        Ok(())
    } else {
        Err(format!("{} 不是有效的 git 工作树标记", marker.display()))
    }
}

/// [`locate`] for callers that need a repository.
pub fn find_root(dir: &Path) -> Result<PathBuf, String> {
    locate(dir)?.ok_or_else(|| {
        format!(
            "{} 不在内容仓库内（找不到 {FILE} 或 EDITORIAL.md）",
            dir.display()
        )
    })
}

/// Whether `HEAD` holds a `barking.toml` that the work tree has changed,
/// staged over or deleted. Never committed (including no git at all, or no
/// commit yet) is `None`: there are no reviewed rules to depart from.
fn policy_drift(root: &Path) -> Result<Option<String>, String> {
    if root.join(".git").symlink_metadata().is_err() {
        return Ok(None);
    }
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .arg("--no-optional-locks")
            .args(args)
            .current_dir(root)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .map_err(|e| format!("无法运行 git：{e}"))
    };
    let failed = |what: &str| format!("{}：git {what} 失败，无法核对 {FILE}", root.display());
    // Exit 1: no commit yet.
    match git(&["rev-parse", "-q", "--verify", "HEAD"])?.status.code() {
        Some(0) => {}
        Some(1) => return Ok(None),
        _ => return Err(failed("rev-parse")),
    }
    let tree = git(&["ls-tree", "--name-only", "HEAD", "--", FILE])?;
    if !tree.status.success() {
        return Err(failed("ls-tree"));
    }
    if tree.stdout.is_empty() {
        return Ok(None);
    }
    // Compare contents with the committed blob rather than ask `git status`,
    // which an `assume-unchanged` or `skip-worktree` bit silences. Line
    // endings are folded: a CRLF checkout of the same rules is not a change.
    let committed = git(&["cat-file", "blob", &format!("HEAD:{FILE}")])?;
    if !committed.status.success() {
        return Err(failed("cat-file"));
    }
    let path = root.join(FILE);
    let fold = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    let same = path.symlink_metadata().is_ok_and(|m| m.is_file())
        && fs::read(&path).is_ok_and(|w| fold(&w) == fold(&committed.stdout));
    Ok((!same).then(|| {
        format!(
            "{}：已提交的 {FILE} 在工作区被删除或改动；提交或还原它之后再运行",
            root.display()
        )
    }))
}

/// Set once by `main` for commands that change nothing: they report drifted
/// rules and go on. Everything else refuses, new commands included.
static READ_ONLY: AtomicBool = AtomicBool::new(false);

pub fn set_read_only() {
    READ_ONLY.store(true, Ordering::Relaxed);
}

fn enforce(config: &Config, read_only: bool) -> Result<(), String> {
    match &config.drift {
        Some(why) if !read_only => Err(why.clone()),
        _ => Ok(()),
    }
}

/// For a command given an issue directory: the rules of the repository that
/// holds it, wherever the command runs; of the current one when `dir` is in
/// none (the command then reports the bad path itself).
pub fn for_issue(dir: &Path) -> Result<Arc<Config>, String> {
    match locate(dir)? {
        Some(_) => for_dir(dir),
        None => current(),
    }
}

/// The configuration of the repository holding `dir`, loaded once per root.
pub fn for_dir(dir: &Path) -> Result<Arc<Config>, String> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Arc<Config>>>> = OnceLock::new();
    let root = find_root(dir)?;
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = cache.lock().map_err(|_| "配置缓存损坏".to_string())?;
    let read_only = READ_ONLY.load(Ordering::Relaxed);
    if let Some(c) = map.get(&root) {
        enforce(c, read_only)?;
        return Ok(Arc::clone(c));
    }
    let c = Arc::new(Config::load(&root)?);
    enforce(&c, read_only)?;
    if let Some(why) = &c.drift {
        eprintln!("warn: {why}（本命令只读，按工作区内容继续）");
    }
    map.insert(root, Arc::clone(&c));
    Ok(c)
}

/// The configuration of the repository holding the current directory.
pub fn current() -> Result<Arc<Config>, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("当前目录：{e}"))?;
    for_dir(&cwd)
}

/// `$TMPDIR/<program name>-<what>` for the current repository (`barking-…`
/// outside one). A repository whose rules cannot be used is an error: another
/// repository's name would point at its scratch files.
pub fn scratch(what: &str) -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("当前目录：{e}"))?;
    match locate(&cwd)? {
        Some(_) => Ok(current()?.scratch(what)),
        None => Ok(std::env::temp_dir().join(format!("{DEFAULT_NAME}-{what}"))),
    }
}

/// A machine key from the current repository's layers. Outside a repository
/// only the process environment counts; a repository whose configuration
/// cannot be read is an error, not "unset".
pub fn get(key: &str) -> Result<Option<String>, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("当前目录：{e}"))?;
    get_from(&cwd, key)
}

fn get_from(dir: &Path, key: &str) -> Result<Option<String>, String> {
    if locate(dir)?.is_none() {
        return Ok(std::env::var(key).ok().filter(|v| !v.trim().is_empty()));
    }
    Ok(for_dir(dir)?.get(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(tag: &str, toml: Option<&str>, dotenv: Option<&str>) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("barking-config-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        if let Some(t) = toml {
            fs::write(dir.join(FILE), t).unwrap();
        }
        if let Some(d) = dotenv {
            fs::write(dir.join(".env"), d).unwrap();
        }
        dir
    }

    #[test]
    fn defaults_without_file() {
        let dir = repo("defaults", None, None);
        let c = Config::load(&dir).unwrap();
        assert_eq!(c.name(), "barking");
        assert_eq!(c.templates, dir.join("templates"));
        assert!(c.scratch("review").ends_with("barking-review"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn layers_resolve_in_order_and_prefix_wins() {
        let dir = repo(
            "layers",
            Some(
                "[app]\nname = \"radar\"\nenv_prefix = \"RADAR\"\n[machine]\nBARKING_WSL_DISTRO = \"file\"\nRADAR_WSL_CODEX = \"file\"\nOPENLIST_ROOT = \"/radar\"\n",
            ),
            Some(
                "# c\nexport RADAR_WSL_CODEX='dot'\nBARKING_ZZ_C=\"dot-generic\"\nBARKING_ZZ_EMPTY=\n",
            ),
        );
        let c = Config::load(&dir).unwrap();
        assert_eq!(
            c.lookup("BARKING_WSL_DISTRO"),
            Some(("file".into(), Layer::File))
        );
        assert_eq!(
            c.lookup("BARKING_WSL_CODEX"),
            Some(("dot".into(), Layer::DotEnv))
        );
        assert_eq!(
            c.lookup("BARKING_ZZ_C"),
            Some(("dot-generic".into(), Layer::DotEnv))
        );
        assert_eq!(c.get("OPENLIST_ROOT").as_deref(), Some("/radar"));
        assert_eq!(c.get("BARKING_ZZ_EMPTY"), None);
        assert_eq!(
            c.aliases("BARKING_CHROME"),
            ["RADAR_CHROME", "BARKING_CHROME"]
        );
        assert_eq!(c.aliases("OPENLIST_URL"), ["OPENLIST_URL"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn lint_rules_default_and_partial_override() {
        let none = repo("lint-none", None, None);
        assert_eq!(Config::load(&none).unwrap().lint().title_max, 20);
        let some = repo(
            "lint-some",
            Some("[lint]\nopening = \"\"\ntotal_max = 0\n"),
            Some("BARKING_LINT_TITLE_MAX=99\n"),
        );
        let c = Config::load(&some).unwrap();
        assert_eq!(c.lint().opening, "");
        assert_eq!(c.lint().total_max, 0);
        // Untouched keys keep AI-Barking's values; .env cannot reach rules.
        assert_eq!(c.lint().title_max, 20);
        assert_eq!(c.lint().slogan, crate::lint::SLOGAN);
        let _ = fs::remove_dir_all(&none);
        let _ = fs::remove_dir_all(&some);
    }

    #[test]
    fn card_rules_default_and_partial_override() {
        let none = repo("cards-none", None, None);
        let c = Config::load(&none).unwrap();
        assert_eq!(c.cards(), &CardRules::default());
        assert_eq!(c.cards().post_cards, [PostCard::Event, PostCard::Bark]);
        let some = repo(
            "cards-some",
            Some("[cards]\ncover = \"none\"\npost_cards = [\"bark\"]\nroundup_min = 1\n"),
            None,
        );
        let c = Config::load(&some).unwrap();
        assert_eq!(c.cards().cover, Cover::None);
        assert_eq!(c.cards().post_cards, [PostCard::Bark]);
        assert_eq!(c.cards().roundup_min, Some(1));
        assert!(c.cards().tldr && c.cards().roundup && !c.cards().gloss_only);
        assert_eq!(c.cards().roundup_max, 10);
        assert_eq!(c.cards().annot_post, AnnotPost::Main);
        let _ = fs::remove_dir_all(&none);
        let _ = fs::remove_dir_all(&some);
    }

    #[test]
    fn dated_layout_leaves_written_keys_and_news_pages_alone() {
        let first = crate::card::BARK_FIRST_FROM;
        let none = repo("dated-none", None, None);
        let c = Config::load(&none).unwrap();
        // The last old issue gets the defaults unchanged.
        assert_eq!(c.cards().clone().dated(Some(2612_1217)), *c.cards());
        for key in [Some(first), None] {
            let new = c.cards().clone().dated(key);
            assert!(!new.tldr && new.roundup && new.bark_first && new.slim_review);
            assert_eq!(new.roundup_last, key.is_some());
            assert_eq!(new.post_cards, [PostCard::Bark, PostCard::Event]);
        }
        // Keys barking.toml writes hold for every issue, even at the default.
        let some = repo(
            "dated-some",
            Some("[cards]\ntldr = true\npost_cards = [\"event\", \"bark\"]\n"),
            None,
        );
        let new = (Config::load(&some).unwrap().cards().clone()).dated(Some(first));
        assert!(new.tldr && new.roundup_last);
        assert_eq!(new.post_cards, [PostCard::Event, PostCard::Bark]);
        // One page per news item has no main post to lead with.
        let radar = repo(
            "dated-radar",
            Some("[cards]\ntldr = false\npost_cards = []\nannot_post = \"roundup\"\n"),
            None,
        );
        let c = Config::load(&radar).unwrap();
        assert_eq!(c.cards().clone().dated(Some(first)), *c.cards());
        for d in [none, some, radar] {
            let _ = fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn card_rules_reject_typos_and_contradictions() {
        for (i, bad) in [
            "cover = \"auto\"",
            "tdlr = false",
            "post_cards = [\"event\", \"event\"]",
            "post_cards = [\"story\"]",
            "roundup = false",
            "annot_post = \"roundup\"",
            "entry_pages = [1, 2]",
            "annot_post = \"roundup\"\npost_cards = []\nentry_pages = [2, 1]",
            "roundup_min = 11",
        ]
        .iter()
        .enumerate()
        {
            let d = repo(
                &format!("cards-bad{i}"),
                Some(&format!("[cards]\n{bad}\n")),
                None,
            );
            assert!(Config::load(&d).is_err(), "{bad}");
            let _ = fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn offsite_publish_review_default_and_override() {
        let none = repo("p4-none", None, None);
        let c = Config::load(&none).unwrap();
        assert_eq!(c.offsite(), &OffsiteRules::default());
        assert_eq!(c.publish().steps.len(), 7);
        assert_eq!(c.publish().scan_rows, ScanRows::Tables);
        assert_eq!(c.review().visual_sections, ["省流卡与批注截图", "速览"]);
        let some = repo(
            "p4-some",
            Some(
                "[offsite]\npinned_root = \"/radar\"\nverified_manifest = true\n[publish]\nsteps = [\"outputs\"]\nscan_rows = \"print\"\n[review]\nvisual_sections = [\"新闻页\"]\n",
            ),
            Some("OPENLIST_PINNED_ROOT=/elsewhere\n"),
        );
        let c = Config::load(&some).unwrap();
        assert_eq!(c.offsite().pinned_root, "/radar");
        assert!(c.offsite().verified_manifest && !c.offsite().materials_only);
        assert_eq!(c.publish().steps, [PublishStep::Outputs]);
        assert_eq!(c.publish().scan_rows, ScanRows::Print);
        assert_eq!(c.review().visual_sections, ["新闻页"]);
        let _ = fs::remove_dir_all(&none);
        let _ = fs::remove_dir_all(&some);
    }

    #[test]
    fn offsite_and_publish_reject_contradictions() {
        for (i, bad) in [
            "[offsite]\npinned_root = \"radar\"",
            "[offsite]\npinned_root = \"/radar/\"",
            "[offsite]\npinned_root = \"/a/../b\"",
            "[offsite]\nforeign_dirs = [\"x\"]",
            "[offsite]\nverified_manifest = true",
            "[publish]\nsteps = []",
            "[publish]\nsteps = [\"outputs\", \"outputs\"]",
            "[publish]\nsteps = [\"output\"]",
            "[publish]\nscan_rows = \"none\"",
        ]
        .iter()
        .enumerate()
        {
            let d = repo(&format!("p4-bad{i}"), Some(bad), None);
            assert!(Config::load(&d).is_err(), "{bad}");
            let _ = fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn unknown_machine_keys_bad_names_and_escaping_templates_are_errors() {
        for (i, bad) in [
            "[machine]\nBARKING_CHORME = \"x\"",
            "[machine]\nRADAR_CHROME = \"x\"",
            "[app]\nname = \"/tmp/x\"",
            "[app]\nname = \"..\"",
            "[app]\nname = \"a/b\"",
            "[app]\nname = \"a\\\\b\"",
            "[templates]\ndir = \"../x\"",
            "[templates]\ndir = \"/etc\"",
        ]
        .iter()
        .enumerate()
        {
            let d = repo(&format!("p5-bad{i}"), Some(bad), None);
            assert!(Config::load(&d).is_err(), "{bad}");
            let _ = fs::remove_dir_all(&d);
        }
        let d = repo(
            "p5-ok",
            Some("[app]\nenv_prefix = \"RADAR\"\n[machine]\nRADAR_CHROME = \"x\""),
            None,
        );
        fs::create_dir_all(d.join("templates")).unwrap();
        // Bytes as checked out: a CRLF checkout keeps its CRLF.
        fs::write(d.join("templates/a.html"), "<p>\r\n</p>\r\n").unwrap();
        let c = Config::load(&d).unwrap();
        assert_eq!(c.template("a.html").unwrap(), "<p>\r\n</p>\r\n");
        assert!(c.template("../barking.toml").is_err());
        assert!(c.template("/etc/hosts").is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc/hosts", d.join("templates/out")).unwrap();
            assert!(c.template("out").is_err());
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn unreadable_dotenv_is_an_error_without_its_content() {
        let d = repo("p5-dotenv", None, None);
        fs::write(d.join(".env"), b"OPENLIST_PASSWORD=hunter2\xff\n").unwrap();
        let err = Config::load(&d).unwrap_err();
        assert!(err.contains(".env") && !err.contains("hunter2"), "{err}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_nested_barking_toml_does_not_shadow_the_work_tree() {
        let d = repo("p5-root", Some(""), None);
        let nested = d.join("docs/2612/1206/images");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join(FILE), "").unwrap();
        // No git anywhere: the nearest file wins, as before.
        assert_eq!(find_root(&nested).unwrap(), nested);
        // `.git` may be a file (linked worktree) naming a real git directory.
        let init = std::process::Command::new("git")
            .args(["init", "-q", "--separate-git-dir"])
            .arg(d.join("real-gitdir"))
            .arg(&d)
            .status()
            .unwrap();
        assert!(init.success());
        assert!(d.join(".git").is_file());
        assert_eq!(find_root(&nested).unwrap(), d);
        // A marker that leads nowhere, or to a directory that merely holds a
        // `HEAD` file, is an error, not "no repository".
        fs::create_dir_all(nested.join("fake-gitdir")).unwrap();
        fs::write(nested.join("fake-gitdir/HEAD"), "ref: refs/heads/main\n").unwrap();
        for bad in ["gitdir: nowhere\n", "garbage\n", "gitdir: fake-gitdir\n"] {
            fs::write(nested.join(".git"), bad).unwrap();
            assert!(locate(&nested).is_err(), "{bad:?}");
            assert!(get_from(&nested, "PATH").is_err(), "{bad:?}");
        }
        fs::remove_file(nested.join(".git")).unwrap();
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn outside_a_repository_the_environment_still_counts() {
        let d = std::env::temp_dir().join(format!("barking-norepo-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        // PATH is set in every test environment and is not a config key.
        assert!(get_from(&d, "PATH").unwrap().is_some());
        assert_eq!(get_from(&d, "BARKING_ZZ_UNSET").unwrap(), None);
        fs::write(d.join(FILE), "[nope]\n").unwrap();
        assert!(get_from(&d, "PATH").is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn a_dangling_barking_toml_is_an_error() {
        let d = std::env::temp_dir().join(format!("barking-dangling-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        std::os::unix::fs::symlink(d.join("gone"), d.join(FILE)).unwrap();
        assert_eq!(locate(&d).unwrap(), Some(d.clone()));
        assert!(Config::load(&d).is_err());
        assert!(get_from(&d, "PATH").is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn committed_rules_may_not_drift() {
        let d = repo("drift", None, None);
        let git = |args: &[&str]| {
            let ok = std::process::Command::new("git")
                .current_dir(&d)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .status()
                .unwrap()
                .success();
            assert!(ok, "{args:?}");
        };
        let drifted = || {
            let c = Config::load(&d).unwrap();
            assert!(enforce(&c, true).is_ok());
            enforce(&c, false).is_err()
        };
        git(&["init", "-q"]);
        // No commit yet, then a commit that never had the file.
        fs::write(d.join(FILE), "# a\n").unwrap();
        assert!(!drifted());
        fs::write(d.join("x"), "x").unwrap();
        git(&["add", "x"]);
        git(&["commit", "-qm", "x"]);
        assert!(!drifted());
        git(&["add", FILE]);
        git(&["commit", "-qm", "toml"]);
        assert!(!drifted());
        fs::write(d.join(FILE), "# b\n").unwrap();
        assert!(drifted());
        git(&["add", FILE]);
        assert!(drifted());
        fs::remove_file(d.join(FILE)).unwrap();
        assert!(drifted());
        git(&["checkout", "-q", "HEAD", "--", FILE]);
        assert!(!drifted());
        // The same rules with CRLF are not a change.
        fs::write(d.join(FILE), "# a\r\n").unwrap();
        assert!(!drifted());
        // A bit that silences `git status` does not hide an edit.
        git(&["update-index", "--assume-unchanged", FILE]);
        fs::write(d.join(FILE), "# c\n").unwrap();
        assert!(drifted());
        git(&["update-index", "--no-assume-unchanged", FILE]);
        // A link is refused before it is read.
        #[cfg(unix)]
        {
            fs::write(d.join("other.toml"), "# a\n").unwrap();
            fs::remove_file(d.join(FILE)).unwrap();
            std::os::unix::fs::symlink(d.join("other.toml"), d.join(FILE)).unwrap();
            let err = Config::load(&d).err().unwrap();
            assert!(err.contains("普通文件"), "{err}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn pinned_roots_are_plain_paths() {
        for ok in ["/radar", "/team/radar"] {
            assert!(is_plain_path(ok), "{ok}");
        }
        for bad in ["", "/", "radar", "/a/", "/a//b", "/a/..", "/a\\b", "/a\tb"] {
            assert!(!is_plain_path(bad), "{bad:?}");
        }
    }

    #[test]
    fn bad_files_are_errors() {
        let typo = repo("typo", Some("[lnit]\nx = 1\n"), None);
        assert!(Config::load(&typo).is_err());
        let prefix = repo("prefix", Some("[app]\nenv_prefix = \"radar\"\n"), None);
        assert!(Config::load(&prefix).is_err());
        let _ = fs::remove_dir_all(&typo);
        let _ = fs::remove_dir_all(&prefix);
    }

    #[test]
    fn timing_limits_default_override_and_refuse_nonsense() {
        let none = repo("timing-none", None, None);
        let d = Config::load(&none).unwrap().timing().clone();
        assert_eq!((d.total, d.plan, d.draft), (30, 3, 6));
        assert_eq!((d.evidence, d.evidence_warn, d.evidence_cap), (8, 15, 20));
        assert_eq!((d.review_draft, d.visual_build), (6, 4));
        assert_eq!((d.review_visual, d.ship), (4, 3));
        let own = repo("timing-own", Some("[timing]\ntotal = 45\n"), None);
        let own_rules = Config::load(&own).unwrap().timing().clone();
        assert_eq!(own_rules, TimingRules { total: 45, ..d });
        let typo = repo("timing-typo", Some("[timing]\ntotla = 45\n"), None);
        assert!(Config::load(&typo).is_err());
        let order = repo("timing-order", Some("[timing]\nevidence = 16\n"), None);
        let e = Config::load(&order).unwrap_err();
        assert!(e.contains("[timing]"), "{e}");
        for dir in [none, own, typo, order] {
            let _ = fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn dotenv_syntax() {
        let m = parse_dotenv(
            "A=1\n  # x\nexport B = \"two words\"\nC='q'\nnot a pair\nD=\"unbalanced\n",
        );
        assert_eq!(m["A"], "1");
        assert_eq!(m["B"], "two words");
        assert_eq!(m["C"], "q");
        assert_eq!(m["D"], "\"unbalanced");
        assert!(!m.contains_key("not a pair"));
    }

    #[test]
    fn unquote_strips_one_matching_pair() {
        assert_eq!(unquote("\"a b\""), "a b");
        assert_eq!(unquote("'a\"b'"), "a\"b");
        assert_eq!(unquote("plain"), "plain");
        assert_eq!(unquote("'mixed\""), "'mixed\"");
        assert_eq!(unquote("'"), "'");
        assert_eq!(unquote("''"), "");
    }
}
