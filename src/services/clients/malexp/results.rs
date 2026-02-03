use crate::services::clients::malexp::MalexpClient;
use crate::domain::json::jobs::results::{
    StageKind,
    StageResult,
    AnalyzerResult,
    ExpanderResult,
    AugmentorResult,
    EncoderResult,
    DetectorResult,
    ExplainerResult,
};
use crate::consts::client::malexp;

impl StageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            StageKind::Analyzer  => "analyzer",
            StageKind::Expander  => "expander",
            StageKind::Augmentor => "augmentor",
            StageKind::Encoder   => "encoder",
            StageKind::Detector  => "detector",
            StageKind::Explainer => "explainer",
        }
    }
}

impl MalexpClient {
    async fn get_stage_json<T>(&self, job_id: &str, stage: StageKind) -> anyhow::Result<T>
    where
        T: for<'de> serde::Deserialize<'de>
    {
        let path = format!("{}/{}{}/{}", malexp::JOBS, job_id, malexp::RESULTS, stage.as_str());
        self.get_json::<T>(&path).await
    }

    pub async fn get_job_results(&self, job_id: &str, stage: StageKind) -> anyhow::Result<StageResult> {
        macro_rules! fetch_wrap {
            ($T:ty, $V:ident) => {{
                let r: $T = self.get_stage_json(job_id, stage).await?;
                StageResult::$V(r)
            }};
        }
        Ok(match stage{
            StageKind::Analyzer  => fetch_wrap!(AnalyzerResult, Analyzer),
            StageKind::Expander  => fetch_wrap!(ExpanderResult, Expander),
            StageKind::Augmentor => fetch_wrap!(AugmentorResult, Augmentor),
            StageKind::Encoder   => fetch_wrap!(EncoderResult, Encoder),
            StageKind::Detector  => fetch_wrap!(DetectorResult, Detector),
            StageKind::Explainer => fetch_wrap!(ExplainerResult, Explainer),
        })
        // Ok(match stage {
        //     StageKind::Analyzer  => StageResult::Analyzer(self.get_stage_json(job_id, stage).await?),
        //     StageKind::Expander  => StageResult::Expander(self.get_stage_json(job_id, stage).await?),
        //     StageKind::Augmentor => StageResult::Augmentor(self.get_stage_json(job_id, stage).await?),
        //     StageKind::Encoder   => StageResult::Encoder(self.get_stage_json(job_id, stage).await?),
        //     StageKind::Detector  => StageResult::Detector(self.get_stage_json(job_id, stage).await?),
        //     StageKind::Explainer => StageResult::Explainer(self.get_stage_json(job_id, stage).await?),
        // })
    }
}
