use std::{collections::HashMap, time::Instant};

use hand_signs::{HandSign, PhalanxStatus};
use sensors::Sensors;

/// The number of samples used in the average of a flex sensor
const SENSOR_AVERAGE_WINDOW: usize = 20;
/// The length of the recorded history of each flex sensor
const SENSOR_HISTORY_LENGTH: usize = SENSOR_AVERAGE_WINDOW + 1;
/// How similiar a user's sign has to be to another sign for
/// detection to trigger
const SIMILARITY_THRESHOLD: f32 = 0.90;

/// The state of a users hand and their current sign
pub struct Hand {
    sensors: Sensors,
    sensor_history: [[u16; SENSOR_HISTORY_LENGTH]; 9],
    time_since_update: Instant,
    time_since_prev_update: Instant,
    pub current_sign: HandSign,
    pub bendtime_info: Option<([f32; 9], Instant)>,
    word_to_sign: HashMap<String, HandSign>,
}

impl Hand {
    /// Creates a new Hand struct
    pub fn new(word_to_sign: HashMap<String, HandSign>) -> Self {
        let mut sensors = Sensors::new().expect("should be able to initialize sensors");

        let time_since_prev_update = Instant::now();
        let mut sensor_history = [[0_u16; SENSOR_HISTORY_LENGTH]; 9];
        for history_index in 0..SENSOR_HISTORY_LENGTH {
            let current_sensor_output =
                sensors.read().expect("should be able to read from sensors");

            for phalanx_index in 0..9 {
                sensor_history[phalanx_index][history_index] = current_sensor_output[phalanx_index];
            }
        }
        let time_since_update = Instant::now();

        Hand {
            sensors,
            sensor_history,
            time_since_update,
            time_since_prev_update,
            current_sign: HandSign::neutral_position(),
            bendtime_info: None,
            word_to_sign,
        }
    }

    /// Processes the current flex sensors inputs and returns a word from
    /// the given handsign dictionary, if a handsign has been created
    pub fn update(&mut self) -> Option<String> {
        self.time_since_prev_update = self.time_since_update;

        let current_sensor_output = self
            .sensors
            .read()
            .expect("should be able to read from sensors");

        let sensor_history = &mut self.sensor_history;
        for phalanx_index in 0..9 {
            sensor_history[phalanx_index].rotate_right(1);
            sensor_history[phalanx_index][0] = current_sensor_output[phalanx_index];
        }

        self.time_since_update = Instant::now();

        let finger_accelerations = self.get_finger_accelerations();
        let finger_changes: [Option<PhalanxStatus>; 9] = finger_accelerations.map(|x| {
            if x > 5.0 {
                Some(PhalanxStatus::Neutral)
            } else if x < -5.0 {
                Some(PhalanxStatus::Bent)
            } else {
                None
            }
        });

        if self.current_sign.as_bendtime().iter().any(|x| *x > 0.0) {
            let deltatime = (self.time_since_update - self.time_since_prev_update).as_secs_f32();

            let (mut bendtime, bendtime_start) = match self.bendtime_info {
                Some((bendtime, bendtime_start)) => (bendtime, bendtime_start),
                None => ([0.0; 9], self.time_since_update),
            };

            let current_sign = self.current_sign.as_bendtime();

            bendtime
                .iter_mut()
                .enumerate()
                .filter(|&(i, _)| current_sign[i] == 1.0)
                .for_each(|(_, x)| *x += deltatime);

            self.bendtime_info = Some((bendtime, bendtime_start));
        }

        let mut detected_word: Option<String> = None;

        if self.current_sign.as_bendtime().iter().all(|x| *x == 0.0) {
            if let Some((bendtime, bendtime_start)) = self.bendtime_info {
                let bendtime_duration = (self.time_since_update - bendtime_start).as_secs_f32();
                let adjusted_bendtime: [f32; 9] = bendtime
                    .iter()
                    .map(|x| x / bendtime_duration)
                    .collect::<Vec<f32>>()
                    .try_into()
                    .expect("should have the same length iterator");

                let word_similarities: HashMap<String, f32> = self
                    .word_to_sign
                    .iter()
                    .map(|(word, sign)| {
                        (word.clone(), sign.similarity_to_bendtime(adjusted_bendtime))
                    })
                    .collect();

                detected_word = word_similarities
                    .into_iter()
                    .filter(|&(_, similarity)| similarity > SIMILARITY_THRESHOLD)
                    .max_by(|&(_, a), &(_, b)| a.total_cmp(&b))
                    .map(|(word, _)| word);

                self.bendtime_info = None;

                println!("action finished!");
            }
        }

        self.apply_finger_changes(&finger_changes);

        detected_word
    }

    /// Change the state of tracked fingers based on an array of Option<PhalanxStatus>
    fn apply_finger_changes(&mut self, finger_changes: &[Option<PhalanxStatus>; 9]) {
        let update_phalanx = |phalanx: &mut PhalanxStatus, val: Option<PhalanxStatus>| match val {
            Some(x) => *phalanx = x,
            None => {}
        };

        update_phalanx(&mut self.current_sign.pinky_mcp, finger_changes[0]);
        update_phalanx(&mut self.current_sign.pinky_pip, finger_changes[1]);
        update_phalanx(&mut self.current_sign.ring_mcp, finger_changes[2]);
        update_phalanx(&mut self.current_sign.ring_pip, finger_changes[3]);
        update_phalanx(&mut self.current_sign.middle_mcp, finger_changes[4]);
        update_phalanx(&mut self.current_sign.middle_pip, finger_changes[5]);
        update_phalanx(&mut self.current_sign.index_mcp, finger_changes[6]);
        update_phalanx(&mut self.current_sign.index_pip, finger_changes[7]);
        update_phalanx(&mut self.current_sign.thumb, finger_changes[8]);
    }

    /// Return the current position of each finger segment, represented by an array of f32
    /// 0.0 means neutral, 1.0 means curled
    fn get_finger_positions(&self) -> [f32; 9] {
        let average_finger_positions: [f32; 9] = self.sensor_history.map(|phalanx_history| {
            let phalanx_history = phalanx_history.iter().map(|x| *x as f32);
            let sum: f32 = phalanx_history.take(SENSOR_AVERAGE_WINDOW).sum();
            let mean = sum / (SENSOR_AVERAGE_WINDOW as f32);
            mean
        });

        average_finger_positions
    }

    /// Return the current acceleration of each finger segment as an array of f32
    /// 0.0 means neutral, 1.0 means curled
    pub fn get_finger_accelerations(&self) -> [f32; 9] {
        let average_finger_positions = self.get_finger_positions();

        let prev_average_finger_positions: [f32; 9] = self.sensor_history.map(|phalanx_history| {
            let phalanx_history = phalanx_history.iter().map(|x| *x as f32);
            let sum: f32 = phalanx_history.skip(1).take(SENSOR_AVERAGE_WINDOW).sum();
            let mean = sum / (SENSOR_AVERAGE_WINDOW as f32);
            mean
        });

        let change_in_time = (self.time_since_update - self.time_since_prev_update).as_secs_f32();

        let finger_accelerations: [f32; 9] = average_finger_positions
            .into_iter()
            .zip(prev_average_finger_positions)
            .map(|(final_pos, initial_pos)| (final_pos - initial_pos) / change_in_time)
            .collect::<Vec<f32>>()
            .try_into()
            .expect("num of items should not have changed");

        finger_accelerations
    }
}
