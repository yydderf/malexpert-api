#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct AnalyzerImport {
    pub name: String,
    pub offset: usize,
    pub islib: bool,
    pub libname: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct AnalyzerResult {
    // ignores "arch" entry
    pub libraries: Vec<String>,
    pub imports: Vec<AnalyzerImport>,
}

// return {"total_embed": tot_cnt, "null_embed": imp_lib_cnt}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct EncoderResult {
    pub total_embed: usize,
    pub null_embed: usize,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct ExpanderResult {
    pub orig_func: usize,
    pub expd_func: usize,
    pub expded_df: Vec<AnalyzerImport>,
}

// return {"total_func_before": enc_embed_tot, "null_embed_before": enc_embed_null,
//         "total_func_after": aug_embed_tot, "null_embed_after": aug_embed_null}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct AugmentorResult {
    pub total_embed: usize,
    pub null_embed_before: usize,
    pub null_embed_after: usize,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct DetectorResult {
    pub benign_prob: f32,
    pub malicious_prob: f32,
}

//  "nodes": [
//    {
//      "id": 0,
//      "label": "fcn.0040101c",
//      "importance": 0.25053054094314575
//    },
//  "links": [
//    {
//      "source": 0,
//      "target": 3,
//      "importance": 0.1735733598470688
//    },

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct GraphNode {
    pub id: u32,
    pub label: String,
    pub importance: f32,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct GraphLink {
    pub source: u32,
    pub target: u32,
    pub importance: f32,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct ExplainerGraph {
    pub nodes: Vec<GraphNode>,
    pub links: Vec<GraphLink>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct ExplainerResult {
    pub graph: ExplainerGraph,
}

// {
//   "stage": "Encoder",
//   "result": {
//     "...": "..."
//   }
// }

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "stage", content = "result")]
pub(crate) enum StageResult {
    Analyzer(AnalyzerResult),
    Expander(ExpanderResult),
    Augmentor(AugmentorResult),
    Encoder(EncoderResult),
    Detector(DetectorResult),
    Explainer(ExplainerResult),
}

#[derive(Debug)]
pub(crate) enum StageKind {
    Analyzer,
    Expander,
    Augmentor,
    Encoder,
    Detector,
    Explainer,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct TempGraphItem {
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intensity: Option<f32>,

}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct TempGraphDelta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nodes: Option<Vec<TempGraphItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edges: Option<Vec<TempGraphItem>>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct TimeStamp {
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct TempGraph {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create: Option<TempGraphDelta>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update: Option<TempGraphDelta>,
    pub ts: TimeStamp,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct StageTempGraph {
    pub stage: String,
    pub temp_graph: TempGraph,
}
