//! 古籍原典、格局出處、合盤知識、倪海廈《天紀》、王亭之中州派、朱雲山《南北派斷訣》、深谷老人《紫微星訣》與《深谷秘訣》（重點版）語料檢索模組（純記憶體唯讀索引）。

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::Error;

const DEFAULT_LIMIT: usize = 8;
const MAX_LIMIT: usize = 25;

#[derive(Debug, Clone, Deserialize)]
struct ClassicsFile {
    #[serde(default)]
    entries: Vec<ClassicEntry>,
}

/// 單筆古籍原典段落。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ClassicEntry {
    /// 段落唯一編號。
    pub id: String,
    /// 典籍代碼（`gusuifu` / `quanji` / `quanshu`）。
    pub book_slug: String,
    /// 典籍書名。
    pub book_title: String,
    /// 成書朝代。
    pub dynasty: String,
    /// 作者或編者。
    pub author: String,
    /// 章節標題。
    pub chapter_title: String,
    /// 章節副標題。
    #[serde(default)]
    pub chapter_subtitle: String,
    /// 古籍原文。
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
struct NishiFile {
    #[serde(default)]
    entries: Vec<NishiEntry>,
}

/// 單筆倪海廈《天紀》原話或精讀紀錄。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct NishiEntry {
    /// 條目編號。
    pub id: String,
    /// 語料來源標識。
    pub source: String,
    /// 對應集數或講次（如 `P09`、`2上`）。
    pub episode: String,
    /// 精讀區塊編號。
    pub block: u32,
    /// 影片起始時間碼。
    pub time_start: String,
    /// 影片結束時間碼。
    pub time_end: String,
    /// 條目類別（`口述` / `板书` / `原话`）。
    pub category: String,
    /// 原文內容。
    pub text: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ZhongzhouFile {
    #[serde(default)]
    entries: Vec<ZhongzhouEntry>,
}

/// 單筆王亭之中州派講義段落。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ZhongzhouEntry {
    /// 條目編號。
    pub id: String,
    /// 流派標記（如 `中州派（王亭之）`）。
    #[serde(default)]
    pub school: String,
    /// 講義篇章分類（如 `初階講義`、`深造講義上`、`深造講義下`、`王亭之談斗數`）。
    pub section: String,
    /// 原始文章編號。
    #[serde(default)]
    pub post_id: String,
    /// 文章標題。
    #[serde(default)]
    pub title: String,
    /// 原始檔案相對路徑。
    #[serde(default)]
    pub source_path: String,
    /// 原始文章連結。
    #[serde(default)]
    pub url: String,
    /// 段落序號。
    pub seq: u32,
    /// 講義段落內容。
    pub text: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ZhuYunshanFile {
    #[serde(default)]
    entries: Vec<ZhuYunshanEntry>,
}

/// 單筆朱雲山《紫微斗數南北派斷訣》條目。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ZhuYunshanEntry {
    /// 條目編號。
    pub id: String,
    /// 流派與書名標記。
    #[serde(default)]
    pub school: String,
    /// 斷訣分類（如 `南派星宮斷訣`、`北派四化與飛星斷訣`）。
    pub section: String,
    /// 條目序號。
    pub seq: u32,
    /// 斷訣原文內容。
    pub text: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ShengguFile {
    #[serde(default)]
    entries: Vec<ShengguEntry>,
}

/// 單筆深谷老人《紫微星訣》（清抄本）條目。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ShengguEntry {
    /// 條目編號。
    pub id: String,
    /// 流派與書名標記。
    #[serde(default)]
    pub school: String,
    /// 卷別分類（如 `卷一`、`卷二`、`卷三`）。
    pub section: String,
    /// 條目序號。
    pub seq: u32,
    /// 清抄本條文內容。
    pub text: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct ShengguKeyFile {
    #[serde(default)]
    entries: Vec<ShengguKeyEntry>,
}

/// 單筆深谷老人《深谷秘訣》（重點版）條目。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ShengguKeyEntry {
    /// 條目編號。
    pub id: String,
    /// 流派與書名標記。
    #[serde(default)]
    pub school: String,
    /// 分類（如 `諸星吉凶`、`概論`、`命宮`、`夫妻宮`、`紫微星`、`六吉星` 等）。
    pub section: String,
    /// 條目序號。
    pub seq: u32,
    /// 重點版條文內容。
    pub text: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct PatternsCatalogFile {
    #[serde(default)]
    patterns: Vec<PatternCatalogEntry>,
    #[serde(default)]
    heming: HemingCatalog,
}

/// 格局判讀規則與典籍出處條目。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PatternCatalogEntry {
    /// 格局名稱。
    pub name: String,
    /// 格局層級（`excellent` / `good` / `neutral` / `caution`）。
    pub level: String,
    /// 必須滿足條件清單。
    #[serde(default)]
    pub required: Vec<String>,
    /// 加分條件清單。
    #[serde(default)]
    pub bonus: Vec<String>,
    /// 破格警示清單。
    #[serde(default)]
    pub breaking: Vec<String>,
    /// 格局釋義。
    pub description: String,
    /// 古籍或《天紀》原文出處。
    pub source: String,
}

/// 合盤知識庫資料。
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct HemingCatalog {
    /// 十四主星入夫妻宮完整斷語。
    #[serde(default)]
    pub star_in_fuqi: HashMap<String, serde_json::Value>,
    /// 四化入夫妻宮斷語。
    #[serde(default)]
    pub sihua_in_fuqi: HashMap<String, String>,
    /// 婚姻輔助星曜（紅鸞、天喜、孤辰寡宿等）斷語。
    #[serde(default)]
    pub marriage_stars: HashMap<String, String>,
    /// 合盤評分等級標準。
    #[serde(default)]
    pub score_criteria: HashMap<String, String>,
    /// 倪師合盤核心方法論全文。
    #[serde(default)]
    pub methodology: String,
}

/// `ziwei_search_classics` 入參。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchClassicsRequest {
    /// 查詢關鍵字（支援空白分隔多關鍵字 AND 檢索，例如「明珠出海」「紫微 輔弼」「七殺 朝斗」）。
    pub query: String,
    /// 選填：限定典籍（`gusuifu` 骨髓賦 / `quanji` 紫微斗數全集 / `quanshu` 紫微斗數全書）。
    #[serde(default)]
    pub book: Option<String>,
    /// 最多回傳筆數（預設 8，上限 25）。
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `ziwei_search_classics` 回傳結果。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchClassicsResponse {
    /// 原始查詢字串。
    pub query: String,
    /// 符合條件的總筆數。
    pub total_matched: usize,
    /// 回傳的古籍原文清單。
    pub hits: Vec<ClassicEntry>,
}

/// `ziwei_search_nishi_corpus` 入參。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchNishiRequest {
    /// 查詢關鍵字（支援空白分隔多關鍵字 AND 檢索，例如「火貪」「英星入庙」「太阴 化忌」「健康」）。
    pub query: String,
    /// 選填：限定集數（例如 `P09`、`P19`、`2上`）。
    #[serde(default)]
    pub episode: Option<String>,
    /// 選填：限定類別（`口述` / `板书` / `原话`）。
    #[serde(default)]
    pub category: Option<String>,
    /// 最多回傳筆數（預設 8，上限 25）。
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `ziwei_search_nishi_corpus` 回傳結果。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchNishiResponse {
    /// 原始查詢字串。
    pub query: String,
    /// 符合條件的總筆數。
    pub total_matched: usize,
    /// 回傳的《天紀》語料清單。
    pub hits: Vec<NishiEntry>,
    /// 授權聲明。
    pub license_note: String,
}

/// `ziwei_search_zhongzhou` 入參。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchZhongzhouRequest {
    /// 查詢關鍵字（支援空白分隔多關鍵字 AND 檢索，例如「星系 事業宮」「借星」「文昌 考試」「廉相」）。
    pub query: String,
    /// 選填：限定篇章分類（如 `初階講義`、`深造講義上`、`深造講義下`、`王亭之談斗數`）。
    #[serde(default)]
    pub section: Option<String>,
    /// 最多回傳筆數（預設 8，上限 25）。
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `ziwei_search_zhongzhou` 回傳結果。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchZhongzhouResponse {
    /// 原始查詢字串。
    pub query: String,
    /// 流派標記。
    pub school: String,
    /// 符合條件的總筆數。
    pub total_matched: usize,
    /// 回傳的中州派講義段落清單。
    pub hits: Vec<ZhongzhouEntry>,
}

/// `ziwei_search_zhu_yunshan` 入參。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchZhuYunshanRequest {
    /// 查詢關鍵字（支援空白分隔多關鍵字 AND 檢索，例如「祿隨忌走」「財帛 祿入」「自化忌」「文昌」）。
    pub query: String,
    /// 選填：限定分類（如 `南派星宮斷訣`、`北派四化與飛星斷訣`）。
    #[serde(default)]
    pub section: Option<String>,
    /// 最多回傳筆數（預設 8，上限 25）。
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `ziwei_search_zhu_yunshan` 回傳結果。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchZhuYunshanResponse {
    /// 原始查詢字串。
    pub query: String,
    /// 書名與流派標記。
    pub school: String,
    /// 符合條件的總筆數。
    pub total_matched: usize,
    /// 回傳的《南北派斷訣》條目清單。
    pub hits: Vec<ZhuYunshanEntry>,
}

/// `ziwei_search_shenggu` 入參。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchShengguRequest {
    /// 查詢關鍵字（支援空白分隔多關鍵字 AND 檢索，例如「五行生克」「空亡」「財印」「紫府」）。
    pub query: String,
    /// 選填：限定卷別（如 `卷一`、`卷二`、`卷三`）。
    #[serde(default)]
    pub section: Option<String>,
    /// 最多回傳筆數（預設 8，上限 25）。
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `ziwei_search_shenggu` 回傳結果。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchShengguResponse {
    /// 原始查詢字串。
    pub query: String,
    /// 書名與底本標記。
    pub school: String,
    /// 符合條件的總筆數。
    pub total_matched: usize,
    /// 回傳的《紫微星訣》條目清單。
    pub hits: Vec<ShengguEntry>,
}

/// `ziwei_search_shenggu_key` 入參。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchShengguKeyRequest {
    /// 查詢關鍵字（支援空白分隔多關鍵字 AND 檢索，例如「夫妻宮」「天同」「石中隱玉」「羊刃」）。
    pub query: String,
    /// 選填：限定分類（如 `諸星吉凶`、`概論`、`命宮`、`夫妻宮`、`紫微星`、`六吉星`）。
    #[serde(default)]
    pub section: Option<String>,
    /// 最多回傳筆數（預設 8，上限 25）。
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `ziwei_search_shenggu_key` 回傳結果。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SearchShengguKeyResponse {
    /// 原始查詢字串。
    pub query: String,
    /// 書名與重點版標記。
    pub school: String,
    /// 符合條件的總筆數。
    pub total_matched: usize,
    /// 回傳的《深谷秘訣》（重點版）條目清單。
    pub hits: Vec<ShengguKeyEntry>,
}

/// `ziwei_lookup_pattern_source` 入參。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PatternSourceRequest {
    /// 格局名稱、星曜名稱或關鍵字（例如「君臣慶會」「石中隱玉」「羊陀夾忌」「明珠出海」「火贪格」）。
    pub query: String,
    /// 最多回傳筆數（預設 8，上限 25）。
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `ziwei_lookup_pattern_source` 回傳結果。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PatternSourceResponse {
    /// 原始查詢字串。
    pub query: String,
    /// 命中的格局三層條件（必須／加分／破格）與典籍出處。
    pub patterns: Vec<PatternCatalogEntry>,
    /// 命中的古籍原文佐證。
    pub classics_hits: Vec<ClassicEntry>,
    /// 命中的倪師《天紀》原話佐證。
    pub nishi_hits: Vec<NishiEntry>,
}

/// `ziwei_get_heming_guide` 入參。
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HemingGuideRequest {
    /// 選填：查詢特定主星入夫妻宮的斷語與倪師原話（如「紫微」「廉貞」「七殺」「太陽」）；留空則回傳完整合盤方法論與四化／輔星總覽。
    #[serde(default)]
    pub star: Option<String>,
}

/// `ziwei_get_heming_guide` 回傳結果。
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct HemingGuideResponse {
    /// 查詢的主星名稱（若有指定）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub star: Option<String>,
    /// 該主星入夫妻宮之完整斷語（有指定主星時回傳）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub star_detail: Option<serde_json::Value>,
    /// 四化入夫妻宮斷語。
    pub sihua_in_fuqi: HashMap<String, String>,
    /// 婚姻輔助星曜斷語。
    pub marriage_stars: HashMap<String, String>,
    /// 合盤評分等級標準。
    pub score_criteria: HashMap<String, String>,
    /// 倪師合盤核心方法論。
    pub methodology: String,
}

static CLASSICS_CACHE: OnceLock<Vec<ClassicEntry>> = OnceLock::new();
static NISHI_CACHE: OnceLock<Vec<NishiEntry>> = OnceLock::new();
static ZHONGZHOU_CACHE: OnceLock<Vec<ZhongzhouEntry>> = OnceLock::new();
static ZHU_YUNSHAN_CACHE: OnceLock<Vec<ZhuYunshanEntry>> = OnceLock::new();
static SHENGGU_CACHE: OnceLock<Vec<ShengguEntry>> = OnceLock::new();
static SHENGGU_KEY_CACHE: OnceLock<Vec<ShengguKeyEntry>> = OnceLock::new();
static PATTERNS_CACHE: OnceLock<PatternsCatalogFile> = OnceLock::new();

fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("X_ZIWEI_DATA_DIR") {
        return PathBuf::from(dir);
    }
    let local = PathBuf::from("data");
    if local.exists() {
        return local;
    }
    PathBuf::from("/app/data")
}

fn load_classics() -> &'static [ClassicEntry] {
    CLASSICS_CACHE.get_or_init(|| {
        let path = data_dir().join("classics.json");
        match fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<ClassicsFile>(&s).ok())
        {
            Some(file) => file.entries,
            None => {
                tracing::warn!(?path, "classics.json not found or invalid");
                Vec::new()
            }
        }
    })
}

fn load_nishi() -> &'static [NishiEntry] {
    NISHI_CACHE.get_or_init(|| {
        let path = data_dir().join("nishi_corpus.json");
        match fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<NishiFile>(&s).ok())
        {
            Some(file) => file.entries,
            None => {
                tracing::warn!(?path, "nishi_corpus.json not found or invalid");
                Vec::new()
            }
        }
    })
}

fn load_zhongzhou() -> &'static [ZhongzhouEntry] {
    ZHONGZHOU_CACHE.get_or_init(|| {
        let path = data_dir().join("zhongzhou_corpus.json");
        match fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<ZhongzhouFile>(&s).ok())
        {
            Some(file) => file.entries,
            None => {
                tracing::warn!(?path, "zhongzhou_corpus.json not found or invalid");
                Vec::new()
            }
        }
    })
}

fn load_zhu_yunshan() -> &'static [ZhuYunshanEntry] {
    ZHU_YUNSHAN_CACHE.get_or_init(|| {
        let path = data_dir().join("zhu_yunshan_corpus.json");
        match fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<ZhuYunshanFile>(&s).ok())
        {
            Some(file) => file.entries,
            None => {
                tracing::warn!(?path, "zhu_yunshan_corpus.json not found or invalid");
                Vec::new()
            }
        }
    })
}

fn load_shenggu() -> &'static [ShengguEntry] {
    SHENGGU_CACHE.get_or_init(|| {
        let path = data_dir().join("shenggu_corpus.json");
        match fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<ShengguFile>(&s).ok())
        {
            Some(file) => file.entries,
            None => {
                tracing::warn!(?path, "shenggu_corpus.json not found or invalid");
                Vec::new()
            }
        }
    })
}

fn load_shenggu_key() -> &'static [ShengguKeyEntry] {
    SHENGGU_KEY_CACHE.get_or_init(|| {
        let path = data_dir().join("shenggu_key_corpus.json");
        match fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<ShengguKeyFile>(&s).ok())
        {
            Some(file) => file.entries,
            None => {
                tracing::warn!(?path, "shenggu_key_corpus.json not found or invalid");
                Vec::new()
            }
        }
    })
}

fn load_patterns() -> &'static PatternsCatalogFile {
    PATTERNS_CACHE.get_or_init(|| {
        let path = data_dir().join("patterns_catalog.json");
        match fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<PatternsCatalogFile>(&s).ok())
        {
            Some(file) => file,
            None => {
                tracing::warn!(?path, "patterns_catalog.json not found or invalid");
                PatternsCatalogFile::default()
            }
        }
    })
}

fn normalize_zh(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '數' => '数', '宮' => '宫', '祿' => '禄', '權' => '权', '輔' => '辅', '陽' => '阳',
            '陰' => '阴', '機' => '机', '殺' => '杀', '軍' => '军', '門' => '门', '貞' => '贞',
            '馬' => '马', '鈴' => '铃', '羅' => '罗', '鉞' => '钺', '巒' => '峦', '鸞' => '鸾',
            '華' => '华', '蓋' => '盖', '書' => '书', '賦' => '赋', '紀' => '纪', '廈' => '厦',
            '貴' => '贵', '賤' => '贱', '貧' => '贫', '慶' => '庆', '會' => '会', '夾' => '夹',
            '隱' => '隐', '劍' => '剑', '頭' => '头', '帶' => '带', '雙' => '双', '對' => '对',
            '遷' => '迁', '財' => '财', '業' => '业', '產' => '产', '臟' => '脏', '醫' => '医',
            '廚' => '厨', '廳' => '厅', '離' => '离', '別' => '别', '剋' => '克', '沖' => '冲',
            '動' => '动', '變' => '变', '開' => '开', '創' => '创', '發' => '发', '橫' => '横',
            '獨' => '独', '廟' => '庙', '無' => '无', '與' => '与', '為' => '为', '論' => '论',
            '斷' => '断', '語' => '语', '說' => '说', '話' => '话', '飛' => '飞', '轉' => '转',
            '來' => '来', '歲' => '岁', '運' => '运', '氣' => '气', '體' => '体', '關' => '关',
            '係' => '系', '親' => '亲', '兒' => '儿', '婦' => '妇', '緣' => '缘', '壽' => '寿',
            '災' => '灾', '禍' => '祸', '險' => '险', '驚' => '惊', '傷' => '伤', '獄' => '狱',
            '訟' => '讼', '爭' => '争', '奪' => '夺', '敗' => '败', '絕' => '绝', '雜' => '杂',
            '總' => '总', '經' => '经', '傳' => '传', '記' => '记', '註' => '注', '釋' => '释',
            '義' => '义', '條' => '条', '講' => '讲', '學' => '学', '師' => '师', '問' => '问',
            '題' => '题', '實' => '实', '際' => '际', '應' => '应', '該' => '该', '點' => '点',
            '線' => '线', '圖' => '图', '麗' => '丽', '網' => '网', '鳳' => '凤', '龍' => '龙',
            '龜' => '龟', '禪' => '禅', '單' => '单', '驗' => '验', '證' => '证', '設' => '设',
            '簡' => '简', '萬' => '万', '復' => '复', '複' => '复', '惡' => '恶', '兇' => '凶',
            '澤' => '泽', '進' => '进', '達' => '达', '盤' => '盘', '藥' => '药', '術' => '术',
            '洲' => '州', '躔' => '缠', '鋮' => '钺',
            _ => c.to_ascii_lowercase(),
        })
        .collect()
}

fn split_terms(query: &str) -> Vec<String> {
    let norm = normalize_zh(query);
    norm.split_whitespace()
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn matches_all(haystack: &str, terms: &[String]) -> bool {
    let norm = normalize_zh(haystack);
    terms.iter().all(|t| norm.contains(t.as_str()))
}

/// 檢索古籍原典（《骨髓賦》《紫微斗數全集》《紫微斗數全書》）。
pub fn search_classics(req: &SearchClassicsRequest) -> Result<SearchClassicsResponse, Error> {
    let terms = split_terms(&req.query);
    if terms.is_empty() {
        return Err(Error::invalid_argument("query cannot be empty"));
    }
    let limit = req.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let book_filter = req.book.as_deref().map(normalize_zh);

    let mut matched: Vec<ClassicEntry> = load_classics()
        .iter()
        .filter(|e| {
            if let Some(ref b) = book_filter {
                if !normalize_zh(&e.book_slug).contains(b)
                    && !normalize_zh(&e.book_title).contains(b)
                {
                    return false;
                }
            }
            let combined = format!("{} {} {}", e.book_title, e.chapter_title, e.text);
            matches_all(&combined, &terms)
        })
        .cloned()
        .collect();

    let total_matched = matched.len();
    matched.truncate(limit);

    Ok(SearchClassicsResponse {
        query: req.query.clone(),
        total_matched,
        hits: matched,
    })
}

/// 檢索倪海廈《天紀》原話與精讀筆記。
pub fn search_nishi_corpus(req: &SearchNishiRequest) -> Result<SearchNishiResponse, Error> {
    let terms = split_terms(&req.query);
    if terms.is_empty() {
        return Err(Error::invalid_argument("query cannot be empty"));
    }
    let limit = req.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let ep_filter = req.episode.as_deref().map(normalize_zh);
    let cat_filter = req.category.as_deref().map(normalize_zh);

    let mut matched: Vec<NishiEntry> = load_nishi()
        .iter()
        .filter(|e| {
            if let Some(ref ep) = ep_filter {
                if !normalize_zh(&e.episode).contains(ep) {
                    return false;
                }
            }
            if let Some(ref cat) = cat_filter {
                if !normalize_zh(&e.category).contains(cat) {
                    return false;
                }
            }
            matches_all(&e.text, &terms)
        })
        .cloned()
        .collect();

    let total_matched = matched.len();
    matched.truncate(limit);

    Ok(SearchNishiResponse {
        query: req.query.clone(),
        total_matched,
        hits: matched,
        license_note: "倪海廈《天紀》原話語料採用 CC BY-NC-SA 4.0（僅限非商業學習研究引用）。".to_string(),
    })
}

/// 檢索王亭之中州派講義（《初階講義》《深造講義上》《深造講義下》《王亭之談斗數》）。
pub fn search_zhongzhou_corpus(req: &SearchZhongzhouRequest) -> Result<SearchZhongzhouResponse, Error> {
    let terms = split_terms(&req.query);
    if terms.is_empty() {
        return Err(Error::invalid_argument("query cannot be empty"));
    }
    let limit = req.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let sec_filter = req.section.as_deref().map(normalize_zh);

    let mut matched: Vec<ZhongzhouEntry> = load_zhongzhou()
        .iter()
        .filter(|e| {
            if let Some(ref sec) = sec_filter {
                if !normalize_zh(&e.section).contains(sec)
                    && !normalize_zh(&e.title).contains(sec)
                {
                    return false;
                }
            }
            let combined = format!("{} {} {}", e.section, e.title, e.text);
            matches_all(&combined, &terms)
        })
        .cloned()
        .collect();

    let total_matched = matched.len();
    matched.truncate(limit);

    Ok(SearchZhongzhouResponse {
        query: req.query.clone(),
        school: "中州派（王亭之）".to_string(),
        total_matched,
        hits: matched,
    })
}

/// 檢索朱雲山《紫微斗數南北派斷訣》條目。
pub fn search_zhu_yunshan_corpus(
    req: &SearchZhuYunshanRequest,
) -> Result<SearchZhuYunshanResponse, Error> {
    let terms = split_terms(&req.query);
    if terms.is_empty() {
        return Err(Error::invalid_argument("query cannot be empty"));
    }
    let limit = req.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let sec_filter = req.section.as_deref().map(normalize_zh);

    let mut matched: Vec<ZhuYunshanEntry> = load_zhu_yunshan()
        .iter()
        .filter(|e| {
            if let Some(ref sec) = sec_filter {
                if !normalize_zh(&e.section).contains(sec) {
                    return false;
                }
            }
            let combined = format!("{} {}", e.section, e.text);
            matches_all(&combined, &terms)
        })
        .cloned()
        .collect();

    let total_matched = matched.len();
    matched.truncate(limit);

    Ok(SearchZhuYunshanResponse {
        query: req.query.clone(),
        school: "朱雲山《紫微斗數南北派斷訣》".to_string(),
        total_matched,
        hits: matched,
    })
}

/// 檢索深谷老人《紫微星訣》（清抄本）條目。
pub fn search_shenggu_corpus(
    req: &SearchShengguRequest,
) -> Result<SearchShengguResponse, Error> {
    let terms = split_terms(&req.query);
    if terms.is_empty() {
        return Err(Error::invalid_argument("query cannot be empty"));
    }
    let limit = req.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let sec_filter = req.section.as_deref().map(normalize_zh);

    let mut matched: Vec<ShengguEntry> = load_shenggu()
        .iter()
        .filter(|e| {
            if let Some(ref sec) = sec_filter {
                if !normalize_zh(&e.section).contains(sec) {
                    return false;
                }
            }
            let combined = format!("{} {}", e.section, e.text);
            matches_all(&combined, &terms)
        })
        .cloned()
        .collect();

    let total_matched = matched.len();
    matched.truncate(limit);

    Ok(SearchShengguResponse {
        query: req.query.clone(),
        school: "深谷老人《紫微星訣》（清抄本）".to_string(),
        total_matched,
        hits: matched,
    })
}

/// 檢索深谷老人《深谷秘訣》（重點版）條目。
pub fn search_shenggu_key_corpus(
    req: &SearchShengguKeyRequest,
) -> Result<SearchShengguKeyResponse, Error> {
    let terms = split_terms(&req.query);
    if terms.is_empty() {
        return Err(Error::invalid_argument("query cannot be empty"));
    }
    let limit = req.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let sec_filter = req.section.as_deref().map(normalize_zh);

    let mut matched: Vec<ShengguKeyEntry> = load_shenggu_key()
        .iter()
        .filter(|e| {
            if let Some(ref sec) = sec_filter {
                if !normalize_zh(&e.section).contains(sec) {
                    return false;
                }
            }
            let combined = format!("{} {}", e.section, e.text);
            matches_all(&combined, &terms)
        })
        .cloned()
        .collect();

    let total_matched = matched.len();
    matched.truncate(limit);

    Ok(SearchShengguKeyResponse {
        query: req.query.clone(),
        school: "深谷老人《深谷秘訣》（重點版）".to_string(),
        total_matched,
        hits: matched,
    })
}

/// 綜合查詢格局三層判讀條件（必須／加分／破格）、古籍原文與《天紀》原話出處。
pub fn lookup_pattern_source(req: &PatternSourceRequest) -> Result<PatternSourceResponse, Error> {
    let terms = split_terms(&req.query);
    if terms.is_empty() {
        return Err(Error::invalid_argument("query cannot be empty"));
    }
    let limit = req.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);

    let patterns: Vec<PatternCatalogEntry> = load_patterns()
        .patterns
        .iter()
        .filter(|p| {
            let combined = format!(
                "{} {} {} {} {}",
                p.name,
                p.description,
                p.source,
                p.required.join(" "),
                p.breaking.join(" ")
            );
            matches_all(&combined, &terms)
        })
        .take(limit)
        .cloned()
        .collect();

    let classics_hits = search_classics(&SearchClassicsRequest {
        query: req.query.clone(),
        book: None,
        limit: Some(limit.min(6)),
    })?
    .hits;

    let nishi_hits = search_nishi_corpus(&SearchNishiRequest {
        query: req.query.clone(),
        episode: None,
        category: None,
        limit: Some(limit.min(6)),
    })?
    .hits;

    Ok(PatternSourceResponse {
        query: req.query.clone(),
        patterns,
        classics_hits,
        nishi_hits,
    })
}

/// 查詢倪師雙盤合參方法論與十四主星入夫妻宮斷語。
pub fn get_heming_guide(req: &HemingGuideRequest) -> Result<HemingGuideResponse, Error> {
    let heming = &load_patterns().heming;
    let star_detail = req.star.as_deref().and_then(|s| {
        let norm = normalize_zh(s.trim());
        heming
            .star_in_fuqi
            .iter()
            .find(|(k, _)| normalize_zh(k) == norm)
            .map(|(_, v)| v.clone())
    });

    Ok(HemingGuideResponse {
        star: req.star.clone(),
        star_detail,
        sihua_in_fuqi: heming.sihua_in_fuqi.clone(),
        marriage_stars: heming.marriage_stars.clone(),
        score_criteria: heming.score_criteria.clone(),
        methodology: heming.methodology.clone(),
    })
}
