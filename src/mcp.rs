//! MCP 工具面。工具的实现是 [`crate::service::App`]，这里只注册协议。
//!
//! 结果只放一个文本内容块，不放 `structuredContent`：有的客户端只把 `content` 交给模型，有的只交
//! `structuredContent`，同时给两份会让模型读到重复或不同的东西。排盘、运限、主题是 Markdown；
//! 目录与查询是 JSON 文本。服务说明里约束模型行为的句子排在工具介绍之前：有的客户端只取说明的开头一段。
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, ContentBlock, Implementation, ProtocolVersion, ServerCapabilities, ServerInfo,
};
use rmcp::{ErrorData as McpError, ServerHandler, tool, tool_handler, tool_router};
use serde::Serialize;
use serde_json::json;

use crate::birth::BaziRequest;
use crate::corpus::{
    HemingGuideRequest, PatternSourceRequest, SearchClassicsRequest, SearchNishiRequest,
    SearchShengguKeyRequest, SearchShengguRequest, SearchZhongzhouRequest,
    SearchZhuYunshanRequest,
};
use crate::error::Error;
use crate::service::{
    App, CatalogRequest, ChartRequest, DecadalOverviewRequest, HoroscopeRequest, LookupRequest,
    TextView, TopicRequest, YearlyOverviewRequest,
};

/// 一份工具实现，stdio 与 Streamable HTTP 共用。
#[derive(Clone)]
pub struct ZiweiMcp {
    /// 编排层。
    app: App,
    /// `#[tool_router]` 生成的路由表。
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl ZiweiMcp {
    /// 绑定同一份 [`App`]。
    pub fn new(app: App) -> Self {
        Self {
            app,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        name = "ziwei_get_natal_chart",
        title = "紫微斗数本命盘",
        description = "紫微斗数本命盘。给定出生历法、日期、时辰与性别，返回 Markdown 盘面事实：基本信息、十二宫（主星与亮度、辅星、杂耀、生年四化、三方四正、宫干飞化、十二神、大限）、命中的格局。detail=overview 只给总览表与格局。knowledge=summary/full 时在各宫与格局后附知识包释义，省略则只有事实。结果由 x-iztro 计算，不含解读结论。时辰：birth.clock 填 HH:MM，或 birth.time_index 填 0–12（0 早子 00:00–00:59，1 丑，2 寅 … 11 亥，12 晚子 23:00–23:59）；23 点是 12，不是 0。时辰未知先问用户，不要猜。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_get_natal_chart(
        &self,
        Parameters(req): Parameters<ChartRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(text_result(self.app.chart(req).await))
    }

    #[tool(
        name = "ziwei_get_horoscope",
        title = "紫微斗数运限",
        description = "紫微斗数运限。给定生辰与运限目标，返回 Markdown：各层的宫名对照、四化落宫、流耀与行运格局。目标按用户怎么问来给，问到哪一层就答到哪一层，不要比用户问得更细。问某一年（今年、明年、2027 年）：只给 target.year，返回大限、小限、流年和全年各流月一览（每月一行，带阳历起止日）。target.year 是农历年，用公历年份数字表示（2027 指 2027 年正月初一起的丁未年）；不要改填该年 1 月 1 日，春节前的日子仍属上一个农历年。问某个月：流月按农历月起，target.month 是农历月 1–12，比公历月晚三到七周，不要把公历月份直接填进去。用户说农历几月时给 target.year 加 target.month；说「这个月」「下个月」或公历几月时，给 target.date为那个月里的一天（这个月就用今天），结果里的流月就是那天所在的农历月，回答时只讲到流月并说明是农历几月。只有问到具体某一天才按日作答，问到具体时辰才再给 target.clock 或 target.time_index。知道当前日期时「今年」「这个月」直接填，不必追问；用户没给的日期或时辰不要替他编。只给 year 时结果写到流年，标题只有农历年份与流年干支；给 year 加 month 时写到流月，再加流月干支；都不含具体某一天。knowledge=summary/full 时附流耀、格局与流月四化星的知识包释义。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_get_horoscope(
        &self,
        Parameters(req): Parameters<HoroscopeRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(text_result(self.app.horoscope(req).await))
    }

    #[tool(
        name = "ziwei_get_decadal_overview",
        title = "紫微斗数一生大限",
        description = "一生的大限一览：十二个大限（每段十年）各一行，写大限命宫所在的本命宫、虚岁与年份区间、大限干支与四化落宫。用于「这辈子运势走势」「哪段运最好」「三四十岁怎么样」这类跨十年的问题。要看某段里某一年的细节，再用 ziwei_get_horoscope 的 target.year。knowledge=summary/full 时表后附四化星的知识包释义。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_get_decadal_overview(
        &self,
        Parameters(req): Parameters<DecadalOverviewRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(text_result(self.app.decadal_overview(req).await))
    }

    #[tool(
        name = "ziwei_get_yearly_overview",
        title = "紫微斗数流年一览",
        description = "连续若干年的流年一览：每个农历年一行，写干支、正月初一的阳历日期、虚岁、大限与小限所在的本命宫、流年命宫所在的本命宫与流年四化落宫。用于「接下来几年怎么样」「哪年适合结婚、换工作」「三十岁前后几年」这类跨年份的问题，一次调用拿到，不要逐年调 ziwei_get_horoscope。from_year、to_year 是农历年，用公历年份数字表示（2027 指 2027 年正月初一起的丁未年），最多 20 年；问「接下来几年」时从今年开始。要某一年的细节再用 ziwei_get_horoscope 的 target.year。knowledge=summary/full 时表后附四化星的知识包释义。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_get_yearly_overview(
        &self,
        Parameters(req): Parameters<YearlyOverviewRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(text_result(self.app.yearly_overview(req).await))
    }

    #[tool(
        name = "ziwei_find_birth_by_bazi",
        title = "八字反推生辰",
        description = "由八字（年月日时四柱干支，如「丁丑 壬寅 乙巳 丁丑」）反推候选公历生辰。用户只给了八字、没给出生日期时用。返回 JSON：候选的公历日期与时辰序号；同一组八字大约每 60 年出现一次，子时可能同时给出早子与晚子两个候选。按用户的年龄挑出对应的那个，问清性别后用 ziwei_get_natal_chart 排盘，不要自己从八字推算星盘。from_year、to_year 为公历年范围，默认 1900–2100，最多 400 年。四柱阴阳不配（如甲丑）会报参数错误。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_find_birth_by_bazi(
        &self,
        Parameters(req): Parameters<BaziRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.bazi(req).await))
    }

    #[tool(
        name = "ziwei_get_topic_palaces",
        title = "按主题取本命盘材料",
        description = "按主题取本命盘材料。主题（如婚恋、事业、财运）看哪些宫由知识包里该主题的定义决定，不是本服务的规定；定义可用 ziwei_lookup_knowledge kind=topic 查看，可用主题用 ziwei_list_knowledge kind=topic 列出。返回 Markdown：主题说明、选中各宫的事实与星耀释义、落在这些宫的格局、四化释义。只含本命宫位；运限用 ziwei_get_horoscope。这是知识包给的一种取材方式，调用方可以不用它，直接基于 ziwei_get_natal_chart 的完整盘面按自己的方法解读。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_get_topic_palaces(
        &self,
        Parameters(req): Parameters<TopicRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(text_result(self.app.topic(req).await))
    }

    #[tool(
        name = "ziwei_lookup_knowledge",
        title = "查知识包条目",
        description = "按语言无关标识查知识包条目原文，一次 1–20 个。kind 为 star / pattern / palace / mutagen / concept / topic。返回 JSON：条目的名称、正文与摘要；星耀另有门派属性与双星组合，格局另有古籍引文与成立条件，主题另有选宫定义；并注明知识包 id 与版本。标识取自 ziwei_list_knowledge，不接受译名；任一标识不存在则整次失败，不返回相近条目。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_lookup_knowledge(
        &self,
        Parameters(req): Parameters<LookupRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.lookup(req).await))
    }

    #[tool(
        name = "ziwei_list_knowledge",
        title = "知识包目录",
        description = "列出知识包目录：每个条目的标识与显示名，按 star / pattern / palace / mutagen / concept / topic 分段，可用 kind 只列一段。用它把盘面文本里的星名、宫名、格局名对应到 ziwei_lookup_knowledge 需要的标识，以及查看有哪些术语和主题。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_list_knowledge(
        &self,
        Parameters(req): Parameters<CatalogRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.catalog(req).await))
    }

    #[tool(
        name = "ziwei_search_classics",
        title = "检索紫微古籍原典",
        description = "逐字检索《骨髓赋》《紫微斗数全集》《紫微斗数全书》三部公版典籍原文，返回书名、朝代、作者、章节与原文段落，支持繁简容错与空白分隔多关键词查询。用于核实格局与星曜古籍出处，杜绝凭记忆编造赋文。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_search_classics(
        &self,
        Parameters(req): Parameters<SearchClassicsRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.search_classics(req)))
    }

    #[tool(
        name = "ziwei_search_nishi_corpus",
        title = "检索倪海厦《天纪》原话",
        description = "检索倪海厦《天纪》紫微斗数核心原话与精读要点，返回集数、时间码与原文（支持繁简容错与多关键词查询，如「火贪」「英星入庙」「健康」「阳宅」「太阴 化忌」「六亲」）。仅限非商业学习研究引用。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_search_nishi_corpus(
        &self,
        Parameters(req): Parameters<SearchNishiRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.search_nishi_corpus(req)))
    }

    #[tool(
        name = "ziwei_search_zhongzhou",
        title = "检索王亭之中州派講義",
        description = "检索中州派（王亭之）《初階講義》《深造講義上》《深造講義下》《王亭之談斗數》講義段落，支援繁簡容錯與多關鍵字查詢及篇章篩選（如「星系 事業宮」「借星」「文昌 考試」「廉相」）。解盤引用時請明確標註為中州派（王亭之）視角。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_search_zhongzhou(
        &self,
        Parameters(req): Parameters<SearchZhongzhouRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.search_zhongzhou_corpus(req)))
    }

    #[tool(
        name = "ziwei_search_zhu_yunshan",
        title = "检索朱雲山《南北派斷訣》",
        description = "检索朱雲山《紫微斗數南北派斷訣》條目（涵蓋南派星宮現象與北派四化飛星、自化、祿隨忌走、流日應期等斷訣），支援繁簡容錯與多關鍵字查詢及分類篩選。解盤引用時請明確標註為朱雲山《南北派斷訣》視角。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_search_zhu_yunshan(
        &self,
        Parameters(req): Parameters<SearchZhuYunshanRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.search_zhu_yunshan_corpus(req)))
    }

    #[tool(
        name = "ziwei_search_shenggu",
        title = "检索深谷老人《紫微星訣》",
        description = "检索深谷老人《紫微星訣》（清抄本卷一至卷三）條目（涵蓋五行生克制化、空亡、大小行運、星垣妙用與星曜斷訣），支援繁簡容錯與多關鍵字查詢及卷別篩選。引用時請明確標註為深谷老人《紫微星訣》（清抄本）視角並交叉核對通行典籍。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_search_shenggu(
        &self,
        Parameters(req): Parameters<SearchShengguRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.search_shenggu_corpus(req)))
    }

    #[tool(
        name = "ziwei_search_shenggu_key",
        title = "检索深谷老人《深谷秘訣》（重點版）",
        description = "检索深谷老人《深谷秘訣》（重點版）條目（涵蓋諸星吉凶、概論、十二宮、十四主星、六吉星、六殺星、祿馬星、四化星、雜星），支援繁簡容錯與多關鍵字查詢及分類篩選。引用時請明確標註為深谷老人《深谷秘訣》（重點版）視角並交叉核對原典。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_search_shenggu_key(
        &self,
        Parameters(req): Parameters<SearchShengguKeyRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.search_shenggu_key_corpus(req)))
    }

    #[tool(
        name = "ziwei_lookup_pattern_source",
        title = "格局三层判读与典籍出处",
        description = "输入格局名称或星曜组合（如「君臣庆会」「石中隐玉」「羊陀夹忌」「明珠出海」「火贪格」），一次返回格局的「必须条件 / 加分项 / 破格警示」三层判读标准、古籍出处，以及《全书》《全集》《骨髓赋》与倪师《天纪》交叉原文佐证。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_lookup_pattern_source(
        &self,
        Parameters(req): Parameters<PatternSourceRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.lookup_pattern_source(req)))
    }

    #[tool(
        name = "ziwei_get_heming_guide",
        title = "倪师合盘与夫妻宫断语",
        description = "查询倪海厦《天纪》与《全书》双盘合参方法论（夫妻宫与福德宫联参、五步合盘法、天作之合标准、事业合伙禁忌）、十四主星入夫妻宫完整断语及倪师原话，以及四化与红鸾天喜孤辰寡宿速查表。",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn ziwei_get_heming_guide(
        &self,
        Parameters(req): Parameters<HemingGuideRequest>,
    ) -> Result<CallToolResult, McpError> {
        Ok(json_result(self.app.heming_guide(req)))
    }
}

#[tool_handler]
impl ServerHandler for ZiweiMcp {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("x-ziwei", env!("CARGO_PKG_VERSION")))
            .with_protocol_version(ProtocolVersion::V_2026_07_28)
            .with_instructions(
                "Zi Wei Dou Shu (紫微斗数) chart facts, open knowledge pack, classical texts, Zhongzhou school notes, Zhu Yunshan's North/South school notes, Shenggu's Ziwei Xingjue & Shen-Gu Key notes, and Nishi Tianji reference; the reading is yours. \
                 Chart facts are computed, not recalled: never state a star, palace, mutagen or pattern the tools did not return. \
                 If the birth date, calendar, hour or gender is missing, ask for all of it in one friendly question instead of guessing; \
                 23:00-23:59 is time_index 12, not 0. \
                 Tools: ziwei_get_natal_chart, ziwei_get_horoscope, ziwei_get_decadal_overview, ziwei_get_yearly_overview, \
                 ziwei_find_birth_by_bazi, ziwei_get_topic_palaces, ziwei_list_knowledge, ziwei_lookup_knowledge, \
                 ziwei_search_classics (骨髓赋/全集/全书原文), ziwei_search_nishi_corpus (倪师天纪原话与时间码), \
                 ziwei_search_zhongzhou (王亭之中州派講義), ziwei_search_zhu_yunshan (朱雲山南北派斷訣), \
                 ziwei_search_shenggu (深谷老人紫微星訣), ziwei_search_shenggu_key (深谷秘訣重點版), \
                 ziwei_lookup_pattern_source (格局必须/加分/破格三层判读与典籍出处), \
                 ziwei_get_heming_guide (合盘与夫妻宫断语)."
                    .to_string(),
            )
    }
}

impl ZiweiMcp {
    /// 已注册工具的路由表。
    pub fn router(&self) -> &ToolRouter<Self> {
        &self.tool_router
    }
}

/// Markdown 正文；带释义时在文末注明知识包，模型据此区分事实与资料观点的出处。
fn text_result(result: Result<TextView, Error>) -> CallToolResult {
    match result {
        Ok(view) => {
            let mut text = view.text;
            if let Some(pack) = view.pack {
                text.push_str(&format!(
                    "\n---\n释义与主题定义来自知识包 {} {}\n",
                    pack.id, pack.version
                ));
            }
            CallToolResult::success(vec![ContentBlock::text(text)])
        }
        Err(err) => tool_err(err),
    }
}

fn json_result<T: Serialize>(result: Result<T, Error>) -> CallToolResult {
    match result {
        Ok(value) => {
            let text = serde_json::to_string(&value).expect("tool payloads serialize to JSON");
            CallToolResult::success(vec![ContentBlock::text(text)])
        }
        Err(err) => tool_err(err),
    }
}

fn tool_err(err: Error) -> CallToolResult {
    let body = json!({
        "code": err.code.as_str(),
        "message": err.message,
        "retryable": err.code.retryable(),
    });
    CallToolResult::error(vec![ContentBlock::text(body.to_string())])
}
