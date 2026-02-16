use rocket::response::stream::EventStream;
use crate::api::error::APIErrorBody;
use crate::services::clients::malexp::MalexpClient;
use crate::consts::client::malexp;

// event_type - progress / clilog
impl MalexpClient {
    pub async fn get_events(&self, job_id: &str, event_type: &str, event_id: &str) -> Result<EventStream![], APIErrorBody> {
        let path = format!("{}/{}/events/{}", malexp::JOBS, job_id, event_type);
        self.get_event_stream(&path, event_id).await
    }
}
