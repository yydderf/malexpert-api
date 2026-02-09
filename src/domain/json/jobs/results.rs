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

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct EncoderResult {
    pub total_func: usize,
    pub encoded_func: usize,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct ExpanderResult {
    pub orig_func: usize,
    pub expd_func: usize,
    pub expded_df: Vec<AnalyzerImport>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct AugmentorResult {
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct DetectorResult {
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct ExplainerResult {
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

