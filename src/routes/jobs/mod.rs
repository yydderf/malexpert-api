use rocket::Route;

mod events;
mod results;

pub fn routes() -> Vec<Route> {
    routes![
        events::proxy_job_events,
        results::job_results,
        results::job_results_graph,
    ]
}
