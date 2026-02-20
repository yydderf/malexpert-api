use rocket::request::FromParam;
use rocket::State;

use crate::domain::json::jobs::results::{StageKind, StageResult, StageTempGraph};
use crate::api::{error::APIErrorBody, response::APIResponse};
use crate::services::clients::malexp::MalexpClient;

impl<'r> FromParam<'r> for StageKind {
    type Error = &'r str;

    fn from_param(param: &'r str) -> Result<Self, Self::Error> {
        match param {
            "analyzer"  => Ok(Self::Analyzer),
            "expander"  => Ok(Self::Expander),
            "augmentor" => Ok(Self::Augmentor),
            "encoder"   => Ok(Self::Encoder),
            "detector"  => Ok(Self::Detector),
            "explainer" => Ok(Self::Explainer),
            _ => Err(param),
        }
    }
}

#[get("/<job_id>/results/<stage>")]
pub async fn job_results(
    client: &State<MalexpClient>, job_id: &str, stage: StageKind
) -> APIResponse<StageResult> {
    match client.get_job_results(job_id, stage).await {
        Ok(result) => APIResponse::ok(result),
        Err(e) => {
            println!("{}", e);
            APIResponse::err_internal("Internal Server Error", "")
        },
    }
}

#[get("/<job_id>/results/<stage>/graph")]
pub async fn job_results_graph(
    client: &State<MalexpClient>, job_id: &str, stage: StageKind
) -> APIResponse<StageTempGraph> {
    match client.get_job_results_graph(job_id, stage).await {
        Ok(graph) => APIResponse::ok(graph),
        Err(e) => {
            println!("{}", e);
            APIResponse::err_internal("Internal Server Error", "")
        },
    }
}
