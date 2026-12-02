use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::storage::{CollectionEnvelope, NativeStore, StorageError};

const SAVE_DEBOUNCE: Duration = Duration::from_millis(300);
const SAVE_RETRY: Duration = Duration::from_secs(2);

#[derive(Debug)]
enum Command {
    Save {
        revision: u64,
        collection: CollectionEnvelope,
    },
    Flush(Sender<Result<u64, StorageError>>),
    Shutdown,
}

#[derive(Debug)]
pub struct PersistenceWorker {
    sender: Sender<Command>,
    handle: Option<JoinHandle<()>>,
}

impl PersistenceWorker {
    pub fn start(
        store: NativeStore,
        completed: impl Fn(Result<u64, StorageError>) + Send + 'static,
    ) -> Self {
        let (sender, receiver) = mpsc::channel();
        let handle = thread::spawn(move || run_worker(store, receiver, completed));
        Self {
            sender,
            handle: Some(handle),
        }
    }

    pub fn schedule(&self, revision: u64, collection: CollectionEnvelope) -> bool {
        self.sender
            .send(Command::Save {
                revision,
                collection,
            })
            .is_ok()
    }

    /// Saves pending data without consuming the worker. A failure can be retried.
    pub fn flush(&self) -> Result<u64, StorageError> {
        let (reply_sender, reply_receiver) = mpsc::channel();
        self.sender
            .send(Command::Flush(reply_sender))
            .map_err(|_| worker_stopped())?;
        reply_receiver.recv().map_err(|_| worker_stopped())?
    }

    fn stop(&mut self) {
        let _ = self.sender.send(Command::Shutdown);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for PersistenceWorker {
    fn drop(&mut self) {
        self.stop();
    }
}
fn run_worker(
    store: NativeStore,
    receiver: Receiver<Command>,
    completed: impl Fn(Result<u64, StorageError>),
) {
    let mut persisted_revision = 0;
    let mut pending: Option<(u64, CollectionEnvelope)> = None;
    // A failed save keeps `pending`. It reports once, then retries quietly.
    let mut idle_save_due = false;

    loop {
        match receiver.recv_timeout(if idle_save_due {
            SAVE_DEBOUNCE
        } else if pending.is_some() {
            SAVE_RETRY
        } else {
            Duration::from_secs(60)
        }) {
            Ok(Command::Save {
                revision,
                collection,
            }) => {
                let pending_revision = pending.as_ref().map_or(0, |(revision, _)| *revision);
                if revision > persisted_revision && revision > pending_revision {
                    pending = Some((revision, collection));
                    idle_save_due = true;
                }
            }
            Ok(Command::Flush(reply)) => {
                idle_save_due = false;
                let result = flush_pending(&store, &mut pending, &mut persisted_revision);
                let _send_result = reply.send(result);
            }
            Err(RecvTimeoutError::Timeout) if idle_save_due => {
                idle_save_due = false;
                completed(flush_pending(&store, &mut pending, &mut persisted_revision));
            }
            Err(RecvTimeoutError::Timeout) if pending.is_some() => {
                if let Ok(revision) = flush_pending(&store, &mut pending, &mut persisted_revision) {
                    completed(Ok(revision));
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Ok(Command::Shutdown) | Err(RecvTimeoutError::Disconnected) => {
                let _ = flush_pending(&store, &mut pending, &mut persisted_revision);
                return;
            }
        }
    }
}

fn flush_pending(
    store: &NativeStore,
    pending: &mut Option<(u64, CollectionEnvelope)>,
    persisted_revision: &mut u64,
) -> Result<u64, StorageError> {
    let Some((revision, collection)) = pending.take() else {
        return Ok(*persisted_revision);
    };
    if let Err(error) = store.save_collection(&collection) {
        *pending = Some((revision, collection));
        return Err(error);
    }
    *persisted_revision = revision;
    Ok(revision)
}

fn worker_stopped() -> StorageError {
    StorageError::InvalidCollection("persistence worker stopped unexpectedly".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AppModel;
    use crate::storage::LoadOutcome;
    use nota_core::Note;
    use nota_core::transition::ThemePreference;

    #[test]
    fn close_time_flush_persists_only_the_latest_revision() {
        let temp = tempfile::tempdir().unwrap();
        let store = NativeStore::at(temp.path());
        let worker = PersistenceWorker::start(store.clone(), |_| {});
        let revision_one = CollectionEnvelope::new(
            vec![Note::new("Old".to_string(), String::new())],
            Vec::new(),
        );
        let revision_two = CollectionEnvelope::new(
            vec![Note::new("Latest".to_string(), String::new())],
            Vec::new(),
        );

        assert!(worker.schedule(1, revision_one));
        assert!(worker.schedule(2, revision_two.clone()));
        assert!(worker.schedule(1, CollectionEnvelope::empty()));
        assert_eq!(worker.flush().unwrap(), 2);
        assert_eq!(
            store.load_collection().unwrap(),
            LoadOutcome::Ready(revision_two)
        );
    }

    #[test]
    fn a_failed_save_is_written_without_a_new_edit_once_the_disk_recovers() {
        let temp = tempfile::tempdir().unwrap();
        let store = NativeStore::at(temp.path());
        let collection_path = temp.path().join("collection.json");
        std::fs::create_dir(&collection_path).unwrap();
        let (completed, events) = mpsc::channel();
        let worker = PersistenceWorker::start(store.clone(), move |result| {
            completed.send(result).unwrap();
        });
        let collection = CollectionEnvelope::new(
            vec![Note::new("Kept".to_string(), String::new())],
            Vec::new(),
        );

        assert!(worker.schedule(1, collection.clone()));
        assert!(
            events
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
                .is_err()
        );
        std::fs::remove_dir(&collection_path).unwrap();

        assert_eq!(
            events.recv_timeout(SAVE_RETRY * 3).unwrap().unwrap(),
            1,
            "the worker retries on its own"
        );
        assert_eq!(
            store.load_collection().unwrap(),
            LoadOutcome::Ready(collection)
        );
        drop(worker);
    }

    #[test]
    fn dropping_the_worker_saves_an_edit_that_is_still_waiting() {
        let temp = tempfile::tempdir().unwrap();
        let store = NativeStore::at(temp.path());
        let worker = PersistenceWorker::start(store.clone(), |_| {});
        let collection = CollectionEnvelope::new(
            vec![Note::new("Unsaved".to_string(), String::new())],
            Vec::new(),
        );

        assert!(worker.schedule(1, collection.clone()));
        drop(worker);

        assert_eq!(
            store.load_collection().unwrap(),
            LoadOutcome::Ready(collection)
        );
    }

    #[test]
    fn continuous_edits_save_once_after_the_last_edit_is_idle() {
        let temp = tempfile::tempdir().unwrap();
        let store = NativeStore::at(temp.path());
        let (completed, events) = mpsc::channel();
        let worker = PersistenceWorker::start(store.clone(), move |result| {
            completed.send(result).unwrap();
        });
        for revision in 1..=5 {
            let collection = CollectionEnvelope::new(
                vec![nota_core::Note::new(
                    format!("Revision {revision}"),
                    String::new(),
                )],
                Vec::new(),
            );
            assert!(worker.schedule(revision, collection));
            assert!(matches!(
                events.recv_timeout(Duration::from_millis(100)),
                Err(RecvTimeoutError::Timeout)
            ));
        }
        assert_eq!(
            events
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
                .unwrap(),
            5
        );
        assert!(events.try_recv().is_err());
        let LoadOutcome::Ready(collection) = store.load_collection().unwrap() else {
            panic!("the completed save must be readable");
        };
        assert_eq!(collection.notes[0].title, "Revision 5");
        assert_eq!(worker.flush().unwrap(), 5);
    }

    #[test]
    fn a_failed_idle_save_reports_once_and_waits_for_the_next_save_or_flush() {
        let temp = tempfile::tempdir().unwrap();
        let store = NativeStore::at(temp.path());
        let collection_path = temp.path().join("collection.json");
        std::fs::create_dir(&collection_path).unwrap();
        let (completed, events) = mpsc::channel();
        let worker = PersistenceWorker::start(store.clone(), move |result| {
            completed.send(result).unwrap();
        });
        let latest = CollectionEnvelope::new(
            vec![Note::new("Latest".to_string(), String::new())],
            Vec::new(),
        );

        assert!(worker.schedule(1, CollectionEnvelope::empty()));
        assert!(
            events
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
                .is_err()
        );
        thread::sleep(SAVE_DEBOUNCE * 5);
        assert_eq!(events.try_iter().count(), 0, "no retry without a new Save");

        assert!(worker.schedule(2, latest.clone()));
        assert!(
            events
                .recv_timeout(Duration::from_secs(5))
                .unwrap()
                .is_err()
        );
        thread::sleep(SAVE_DEBOUNCE * 5);
        assert_eq!(events.try_iter().count(), 0, "no retry without a new Save");

        std::fs::remove_dir(&collection_path).unwrap();
        assert_eq!(worker.flush().unwrap(), 2);
        assert_eq!(store.load_collection().unwrap(), LoadOutcome::Ready(latest));
    }

    #[test]
    fn native_create_edit_close_and_relaunch_restores_identical_state() {
        let temp = tempfile::tempdir().unwrap();
        let store = NativeStore::at(temp.path());
        let mut app = AppModel::new(CollectionEnvelope::empty(), ThemePreference::System, None);

        assert!(app.quick_capture());
        assert!(app.update_title("Native note".to_string()));
        assert!(app.update_content("Persists through an orderly shutdown.".to_string(),));
        let expected = app.collection();

        let worker = PersistenceWorker::start(store.clone(), |_| {});
        assert!(worker.schedule(app.revision(), expected.clone()));
        assert_eq!(worker.flush().unwrap(), app.revision());

        let LoadOutcome::Ready(reloaded) = store.load_collection().unwrap() else {
            panic!("a valid native collection must relaunch without recovery");
        };
        assert_eq!(reloaded, expected);
        let relaunched = AppModel::new(reloaded, ThemePreference::System, None);
        assert_eq!(relaunched.collection(), expected);
    }
}
