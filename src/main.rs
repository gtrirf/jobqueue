use std::collections::VecDeque;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq, Clone)]
pub enum Status{    
    Pending,
    InProgress {taken_at: Instant},
}


#[derive(Debug, PartialEq, Clone)]
pub struct Job {
    pub id: u64, 
    pub payload: String,
    pub status: Status,
    pub attempts:u8,
}

pub struct JobQueue {
    pending:VecDeque<Job>,
    in_progress: HashMap<u64, Job>,
    next_id:u64,
}

impl JobQueue{
    pub fn new()-> Self {    
        Self{
            jobs: VecDeque::new(),
            next_id:1,
        }
    }

    pub fn add(&mut self, payload:String)-> u64{
        let id = self.next_id;
        self.next_id+=1;
        self.jobs.push_back(
            Job{
                id,
                payload,
                status: Status::Pending,
            };
        )
        id
    }
    
    pub fn take(&mut self, now: Instant)->Option<Job>{
        self.check_timeout();

        let mut job = self.pending.pop_front()?;
        job.attempts+=1;
        self.in_progress.insert(job.id, job);   
        Some(job.clone())
    }
    
    fn check_timeout(&mut self) {
        let limit = Duration::from_secs(3);
        let mut timeouts:Vec<u64> = Vec::new()

        for (id, job) in &self.in_progress {
            if let Status::InProgress {taken_at} = job.status {
                if taken_at.elapsed() > limit {
                    timeouts.push(id);
                }
            }
        }

        for i in &timeouts{
            if self.in_progress.get(i).attempts < 3 {
                
            }
        }
        while i < self.in_progress.len(){
            if let Status::InProgress { taken_at} = self.in_progress.get_mut(&) {
                if taken_at.elapsed() > limit {
                    if  jobs[i].attempts<3{
                        jobs[i].status = Status::Pending;
                    } else {
                        self.jobs.remove(i);
                        continue;
                    }
                }
            }
            i+=1
        }
    }



    pub fn confrim(&mut self, id:u64) -> Result<(), String>{
        if self.
    }

