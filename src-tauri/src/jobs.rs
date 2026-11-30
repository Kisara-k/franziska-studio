//! Background jobs: work that outlives the request that started it. Their actual status is
//! shown in the Background Operations panel, each with its own cancel action.

use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{OpDef, Risk};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

#[derive(Clone, Serialize)]
pub struct Job {
    pub id: String,
    pub kind: String,
    pub title: String,
    /// pending | running | completed | failed | partial | cancelled
    pub status: String,
    pub progress: Option<f64>,
    pub detail: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    /// Where in the application the job was started, for the link back.
    pub origin: Option<String>,
    #[serde(skip)]
    pub cancel: CancellationToken,
}

/// How many finished jobs are kept for inspection.
const KEEP_FINISHED: usize = 40;

pub fn start(core: &Core, kind: &str, title: &str, origin: Option<&str>) -> Job {
    let job = Job {
        id: new_id(),
        kind: kind.to_string(),
        title: title.to_string(),
        status: "running".into(),
        progress: None,
        detail: String::new(),
        started_at: now(),
        finished_at: None,
        origin: origin.map(str::to_string),
        cancel: CancellationToken::new(),
    };
    {
        let mut jobs = core.jobs.lock().unwrap();
        jobs.push(job.clone());
        let finished = jobs.iter().filter(|j| j.finished_at.is_some()).count();
        if finished > KEEP_FINISHED {
            let mut drop = finished - KEEP_FINISHED;
            jobs.retain(|j| {
                if drop > 0 && j.finished_at.is_some() {
                    drop -= 1;
                    false
                } else {
                    true
                }
            });
        }
    }
    core.emit("job.changed", json!({ "id": job.id }));
    job
}

fn update(core: &Core, id: &str, change: impl FnOnce(&mut Job)) {
    {
        let mut jobs = core.jobs.lock().unwrap();
        if let Some(job) = jobs.iter_mut().find(|j| j.id == id) {
            change(job);
        }
    }
    core.emit("job.changed", json!({ "id": id }));
}

pub fn progress(core: &Core, id: &str, progress: Option<f64>, detail: &str) {
    update(core, id, |job| {
        job.progress = progress;
        job.detail = detail.to_string();
    });
}

/// Ends a job with its actual outcome.
pub fn finish(core: &Core, id: &str, status: &str, detail: &str) {
    update(core, id, |job| {
        job.status = status.to_string();
        job.detail = detail.to_string();
        job.finished_at = Some(now());
        if status == "completed" {
            job.progress = Some(1.0);
        }
    });
}

#[derive(Deserialize)]
struct IdInput {
    id: String,
}

fn op_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let jobs = core.jobs.lock().unwrap();
    let mut list: Vec<&Job> = jobs.iter().collect();
    list.reverse();
    Ok(json!(list))
}

fn op_cancel(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    let jobs = core.jobs.lock().unwrap();
    let job = jobs
        .iter()
        .find(|j| j.id == input.id)
        .ok_or_else(|| OpError::not_found("The job"))?;
    if job.finished_at.is_some() {
        return Err(OpError::conflict("This job has already finished."));
    }
    job.cancel.cancel();
    Ok(json!({ "cancelling": true }))
}

fn op_clear(core: &Arc<Core>, _input: Value) -> OpResult {
    core.jobs
        .lock()
        .unwrap()
        .retain(|j| j.finished_at.is_none());
    core.emit("job.changed", json!({}));
    Ok(json!({}))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "job.list",
            "Background jobs with their status",
            Risk::Read,
            op_list,
        ),
        OpDef::new(
            "job.cancel",
            "Cancel one running job",
            Risk::Write,
            op_cancel,
        ),
        OpDef::new(
            "job.clear_finished",
            "Remove finished jobs from the list",
            Risk::Write,
            op_clear,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    #[test]
    fn a_job_reports_its_actual_outcome_and_cannot_be_cancelled_after() {
        let (core, _, _dir) = core();
        let job = start(&core, "test", "A job", None);
        progress(&core, &job.id, Some(0.5), "half");
        execute(&core, "job.cancel", json!({ "id": job.id })).unwrap();
        assert!(job.cancel.is_cancelled());
        finish(
            &core,
            &job.id,
            "cancelled",
            "Stopped at half; nothing was installed.",
        );
        let list = execute(&core, "job.list", Value::Null).unwrap();
        assert_eq!(list[0]["status"], "cancelled");
        assert!(execute(&core, "job.cancel", json!({ "id": job.id })).is_err());
    }
}
