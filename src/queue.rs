use std::collections::VecDeque;
use std::collections::HashMap;
use std::time::Instant;
use crate::config::{JOB_TIMEOUT, MAX_ATTEMPTS};

#[derive(Debug, PartialEq, Clone)]
pub struct Job {
    pub id: u64, 
    pub payload: String,
    pub attempts:u8,
}

pub struct JobQueue {
    pending:VecDeque<Job>,
    in_progress: HashMap<u64, (Job, Instant)>,
    dead: Vec<Job>,
    next_id:u64,
}

impl JobQueue{
    pub fn new()-> Self {    
        Self{
            pending: VecDeque::new(),
            in_progress: HashMap::new(),
            dead: Vec::new(),
            next_id:1,
        }
    }

    pub fn add(&mut self, payload:String)-> u64{
        let id = self.next_id;
        self.next_id+=1;
        self.pending.push_back(
            Job{
                id,
                payload,
                attempts: 0,
            }
        );
        id
    }

    pub fn take(&mut self)->Option<Job>{
        let taken_at = Instant::now();
        self.check_timeout(taken_at);

        let mut job = self.pending.pop_front()?;
        job.attempts+=1;
        self.in_progress.insert(job.id, (job.clone(), taken_at));   
        Some(job)
    }
    
    // for test
    pub fn take_at(&mut self, taken_at: Instant)->Option<Job>{
        self.check_timeout(taken_at);

        let mut job = self.pending.pop_front()?;
        job.attempts+=1;
        self.in_progress.insert(job.id, (job.clone(), taken_at));   
        Some(job)
    }
    
    fn check_timeout(&mut self, now:Instant) {
        let mut timeouts:Vec<u64> = Vec::new();

        for (id, (_, taken_at)) in &self.in_progress {
            if now.duration_since(*taken_at) > JOB_TIMEOUT {
                timeouts.push(*id);
            }
        }

        for id in &timeouts{
            if let Some((job, _)) = self.in_progress.remove(id){
                if job.attempts < MAX_ATTEMPTS{
                    self.pending.push_back(job);
                } else {
                    self.dead.push(job);
                }
            }
        }
    }

    pub fn confirm(&mut self, id:u64) -> Result<(), String>{
        match self.in_progress.remove(&id) {
            Some(_) => Ok(()),
            None => Err(format!("id = {id} Job not found for CONFIRM command")),
        }
    }
    
    pub fn fail(&mut self, id:u64) -> Result<(), String>{
        match self.in_progress.remove(&id) {
            Some((job, _)) => {
                if job.attempts < MAX_ATTEMPTS {
                    self.pending.push_back(job);
                } else {
                    self.dead.push(job);
                }
                Ok(())
            }
            None => Err(format!("id = {id} Job not found for FAIL command!")),
        }
    }

    pub fn from_jobs(jobs: Vec<Job>, next_id:u64) -> Self {
        let mut pending = VecDeque::new();
        let mut in_progress = HashMap::new();
        let now = Instant::now();

        for job in jobs{
            if job.attempts > 0 {
                in_progress.insert(job.id, (job, now));
            } else {
                pending.push_back(job);
            }
        }
        Self { pending, in_progress, dead: Vec::new(), next_id }
    }
    
    
    pub fn drain_dead(&mut self)->Vec<Job>{
        std::mem::take(&mut self.dead)
    }
}