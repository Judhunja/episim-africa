use wasm_bindgen::prelude::*;
use js_sys::Math;
use serde::{Deserialize, Serialize};
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use std::collections::HashMap;

// Import the `console.log` function from the `console` module
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

// Define a macro for easier console logging
macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentState {
    pub id: usize,
    pub position: Position,
    pub age: u8,
    pub constituency: String,
    pub is_urban: bool,
    pub status: DiseaseStatus,
    pub days_infected: u32,
    pub is_at_hospital: bool,
    pub seeks_medical_care: bool,
    pub vaccine_willingness: f32,
    pub is_vaccinated: bool,
    pub immunity_start_date: Option<u32>,
    pub color: String,
    pub activity: Activity,
    pub destination_type: DestinationType,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Position {
    pub lat: f64,
    pub lng: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DiseaseStatus {
    Susceptible,
    Infected,
    Recovered,
    Vaccinated,
    Deceased,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Activity {
    Sleeping,
    Home,
    Working,
    School,
    Social,
    Traveling,
    Hospital,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DestinationType {
    Home,
    Work,
    School,
    Community,
    Hospital,
}

#[derive(Clone, Debug)]
pub struct Agent {
    // Basic properties
    pub id: usize,
    pub position: Position,
    pub age: u8,
    pub constituency: String,
    pub is_urban: bool,
    
    // Disease tracking
    pub status: DiseaseStatus,
    pub days_infected: u32,
    pub incubation_time: u32,
    pub infectious_time: u32,
    pub recovery_time: f32,
    pub infection_severity: InfectionSeverity,
    pub genetic_susceptibility: f32,
    pub comorbidities: Vec<Comorbidity>,
    pub transmission_mode: Option<TransmissionMode>,
    
    // Healthcare
    pub seeks_medical_care: bool,
    pub days_before_seeking_care: u32,
    pub is_at_hospital: bool,
    pub hospital_stay: u32,
    pub hospital_treatment_days: u32,
    pub nearest_hospital_id: Option<usize>,
    pub vaccine_willingness: f32,
    pub is_vaccinated: bool,
    pub immunity_start_date: Option<u32>,
    pub immunity_level: f32,
    
    // Movement and behavior
    pub home_location: Position,
    pub work_location: Option<Position>,
    pub school_location: Option<Position>,
    pub current_destination: Position,
    pub destination_type: DestinationType,
    pub daily_schedule: Vec<ScheduleItem>,
    pub current_activity: Activity,
    pub movement_pattern: MovementPattern,
    pub speed: f64,
    pub daily_contacts: u32,
    pub path: Vec<Position>,
    pub current_path_index: usize,
    
    // Interventions
    pub is_social_distancing: bool,
    pub is_wearing_mask: bool,
    pub is_quarantined: bool,
    
    // RNG for this agent
    rng: ChaCha8Rng,
}

#[derive(Clone, Debug)]
pub enum InfectionSeverity {
    Mild,
    Moderate,
    Severe,
}

#[derive(Clone, Debug)]
pub enum Comorbidity {
    Hypertension,
    Diabetes,
    HIV,
    Tuberculosis,
}

#[derive(Clone, Debug)]
pub enum TransmissionMode {
    Airborne,
    Contact,
    Vector,
    Waterborne,
    Sexual,
}

#[derive(Clone, Debug)]
pub enum MovementPattern {
    HighMobility,
    MediumMobility,
    LowMobility,
    VeryLowMobility,
}

#[derive(Clone, Debug)]
pub struct ScheduleItem {
    pub time: f32, // Hour of day (0-24)
    pub activity: Activity,
    pub destination: DestinationType,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hospital {
    pub id: usize,
    pub name: String,
    pub position: Position,
    pub constituency: String,
    pub capacity: u32,
    pub current_patients: u32,
    pub total_treated: u32,
    pub vaccines_available: u32,
    pub vaccines_administered: u32,
    pub is_urban: bool,
    pub level: HospitalLevel,
    pub staff_count: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum HospitalLevel {
    District,
    Referral,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SimulationParameters {
    pub transmission_rate: f32,
    pub incubation_period: u32,
    pub infectious_period: u32,
    pub recovery_time: u32,
    pub base_fatality_rate: f32,
    pub genetic_susceptibility: f32,
    pub environmental_factor: f32,
    pub seasonal_variation: f32,
    pub immunity_duration: u32,
    pub mobility: f32,
    
    // Interventions
    pub social_distancing: bool,
    pub mask_wearing: bool,
    pub lockdown: bool,
    pub vaccination: bool,
    pub quarantine: bool,
    
    // Transmission modes
    pub airborne_transmission: bool,
    pub contact_transmission: bool,
    pub vector_transmission: bool,
    pub waterborne_transmission: bool,
    pub sexual_transmission: bool,
}

impl Default for SimulationParameters {
    fn default() -> Self {
        Self {
            transmission_rate: 0.03,
            incubation_period: 5,
            infectious_period: 7,
            recovery_time: 14,
            base_fatality_rate: 2.0,
            genetic_susceptibility: 0.2,
            environmental_factor: 0.1,
            seasonal_variation: 0.3,
            immunity_duration: 365,
            mobility: 0.5,
            social_distancing: false,
            mask_wearing: false,
            lockdown: false,
            vaccination: false,
            quarantine: false,
            airborne_transmission: true,
            contact_transmission: true,
            vector_transmission: false,
            waterborne_transmission: false,
            sexual_transmission: false,
        }
    }
}

impl Agent {
    pub fn new(
        id: usize,
        lat: f64,
        lng: f64,
        age: u8,
        constituency: String,
        is_urban: bool,
        rng_seed: u64,
    ) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(rng_seed + id as u64);
        
        let position = Position { lat, lng };
        let home_location = position.clone();
        
        // Determine healthcare behavior
        let seeks_medical_care = rng.gen::<f32>() < 0.77; // 77% seek medical care
        let days_before_seeking_care = rng.gen_range(2..=4); // 2-4 days
        let vaccine_willingness = rng.gen::<f32>(); // 0.0-1.0 vaccine willingness
        
        // Genetic susceptibility
        let genetic_susceptibility = 0.5 + (rng.gen::<f32>() - 0.5) * 2.0 * 0.2;
        
        // Determine comorbidities based on age and demographics
        let mut comorbidities = Vec::new();
        if age >= 40 && rng.gen::<f32>() < 0.245 { // 24.5% hypertension
            comorbidities.push(Comorbidity::Hypertension);
        }
        if age >= 30 && rng.gen::<f32>() < 0.024 { // 2.4% diabetes
            comorbidities.push(Comorbidity::Diabetes);
        }
        if age >= 15 && age <= 49 && rng.gen::<f32>() < 0.048 { // 4.8% HIV
            comorbidities.push(Comorbidity::HIV);
        }
        if rng.gen::<f32>() < 0.005 { // 0.5% tuberculosis
            comorbidities.push(Comorbidity::Tuberculosis);
        }
        
        // Determine infection severity
        let infection_severity = if age < 10 {
            InfectionSeverity::Mild
        } else if age >= 60 || !comorbidities.is_empty() {
            InfectionSeverity::Severe
        } else {
            InfectionSeverity::Moderate
        };
        
        // Movement pattern
        let movement_pattern = if age < 18 {
            MovementPattern::LowMobility
        } else if age >= 65 {
            MovementPattern::VeryLowMobility
        } else if is_urban {
            MovementPattern::MediumMobility
        } else {
            MovementPattern::LowMobility
        };
        
        // Calculate speed and daily contacts
        let speed = match movement_pattern {
            MovementPattern::HighMobility => 0.001,
            MovementPattern::MediumMobility => 0.0007,
            MovementPattern::LowMobility => 0.0004,
            MovementPattern::VeryLowMobility => 0.0002,
        };
        
        let daily_contacts = match movement_pattern {
            MovementPattern::HighMobility => if is_urban { 20 } else { 15 },
            MovementPattern::MediumMobility => if is_urban { 15 } else { 10 },
            MovementPattern::LowMobility => if is_urban { 10 } else { 8 },
            MovementPattern::VeryLowMobility => if is_urban { 5 } else { 3 },
        } + 2; // Add household contacts
        
        // Determine work and school locations
        let work_location = Self::determine_work_location(&home_location, age, is_urban, &mut rng);
        let school_location = Self::determine_school_location(&home_location, age, is_urban, &mut rng);
        
        // Create daily schedule
        let daily_schedule = Self::create_daily_schedule(
            &work_location,
            &school_location,
            is_urban,
            &mut rng
        );
        
        Self {
            id,
            position,
            age,
            constituency,
            is_urban,
            status: DiseaseStatus::Susceptible,
            days_infected: 0,
            incubation_time: 0,
            infectious_time: 0,
            recovery_time: 0.0,
            infection_severity,
            genetic_susceptibility,
            comorbidities,
            transmission_mode: None,
            seeks_medical_care,
            days_before_seeking_care,
            is_at_hospital: false,
            hospital_stay: 0,
            hospital_treatment_days: 0,
            nearest_hospital_id: None,
            vaccine_willingness,
            is_vaccinated: false,
            immunity_start_date: None,
            immunity_level: rng.gen(),
            home_location: home_location.clone(),
            work_location,
            school_location,
            current_destination: home_location.clone(),
            destination_type: DestinationType::Home,
            daily_schedule,
            current_activity: Activity::Sleeping,
            movement_pattern,
            speed,
            daily_contacts,
            path: Vec::new(),
            current_path_index: 0,
            is_social_distancing: false,
            is_wearing_mask: false,
            is_quarantined: false,
            rng,
        }
    }
    
    fn determine_work_location(
        home: &Position,
        age: u8,
        is_urban: bool,
        rng: &mut ChaCha8Rng,
    ) -> Option<Position> {
        if age < 16 || age > 65 {
            return None;
        }
        if age < 18 && rng.gen::<f32>() > 0.1 {
            return None;
        }
        if age >= 60 && rng.gen::<f32>() > 0.3 {
            return None;
        }
        
        let max_distance = if is_urban { 0.1 } else { 0.05 };
        Some(Position {
            lat: home.lat + (rng.gen::<f64>() - 0.5) * max_distance,
            lng: home.lng + (rng.gen::<f64>() - 0.5) * max_distance,
        })
    }
    
    fn determine_school_location(
        home: &Position,
        age: u8,
        is_urban: bool,
        rng: &mut ChaCha8Rng,
    ) -> Option<Position> {
        if age < 4 || age > 25 {
            return None;
        }
        
        let max_distance = if age >= 14 && age <= 18 {
            0.05 // Secondary school
        } else if age >= 19 && age <= 25 && rng.gen::<f32>() < 0.3 {
            if is_urban { 0.15 } else { 0.1 } // University
        } else if age >= 19 {
            return None; // Most adults don't attend school
        } else {
            0.02 // Primary school
        };
        
        Some(Position {
            lat: home.lat + (rng.gen::<f64>() - 0.5) * max_distance,
            lng: home.lng + (rng.gen::<f64>() - 0.5) * max_distance,
        })
    }
    
    fn create_daily_schedule(
        work_location: &Option<Position>,
        school_location: &Option<Position>,
        is_urban: bool,
        rng: &mut ChaCha8Rng,
    ) -> Vec<ScheduleItem> {
        let mut schedule = Vec::new();
        
        if school_location.is_some() {
            // Student schedule
            schedule.extend(vec![
                ScheduleItem { time: 0.0, activity: Activity::Sleeping, destination: DestinationType::Home },
                ScheduleItem { time: 6.0, activity: Activity::Home, destination: DestinationType::Home },
                ScheduleItem { time: 7.0, activity: Activity::Traveling, destination: DestinationType::School },
                ScheduleItem { time: 8.0, activity: Activity::School, destination: DestinationType::School },
                ScheduleItem { time: 15.0, activity: Activity::Traveling, destination: DestinationType::Home },
                ScheduleItem { time: 16.0, activity: Activity::Home, destination: DestinationType::Home },
                ScheduleItem { time: 18.0, activity: Activity::Social, destination: DestinationType::Community },
                ScheduleItem { time: 20.0, activity: Activity::Home, destination: DestinationType::Home },
                ScheduleItem { time: 22.0, activity: Activity::Sleeping, destination: DestinationType::Home },
            ]);
        } else if work_location.is_some() {
            // Worker schedule
            let work_start = if is_urban { 8.0 } else { 7.0 };
            let work_end = work_start + 8.0 + rng.gen_range(0.0..2.0);
            
            schedule.extend(vec![
                ScheduleItem { time: 0.0, activity: Activity::Sleeping, destination: DestinationType::Home },
                ScheduleItem { time: 6.0, activity: Activity::Home, destination: DestinationType::Home },
                ScheduleItem { time: work_start - 1.0, activity: Activity::Traveling, destination: DestinationType::Work },
                ScheduleItem { time: work_start, activity: Activity::Working, destination: DestinationType::Work },
                ScheduleItem { time: work_end, activity: Activity::Traveling, destination: DestinationType::Home },
                ScheduleItem { time: work_end + 1.0, activity: Activity::Home, destination: DestinationType::Home },
                ScheduleItem { time: 19.0, activity: Activity::Social, destination: DestinationType::Community },
                ScheduleItem { time: 21.0, activity: Activity::Home, destination: DestinationType::Home },
                ScheduleItem { time: 23.0, activity: Activity::Sleeping, destination: DestinationType::Home },
            ]);
        } else {
            // Non-working schedule
            schedule.extend(vec![
                ScheduleItem { time: 0.0, activity: Activity::Sleeping, destination: DestinationType::Home },
                ScheduleItem { time: 7.0, activity: Activity::Home, destination: DestinationType::Home },
                ScheduleItem { time: 10.0, activity: Activity::Social, destination: DestinationType::Community },
                ScheduleItem { time: 12.0, activity: Activity::Home, destination: DestinationType::Home },
                ScheduleItem { time: 15.0, activity: Activity::Social, destination: DestinationType::Community },
                ScheduleItem { time: 17.0, activity: Activity::Home, destination: DestinationType::Home },
                ScheduleItem { time: 22.0, activity: Activity::Sleeping, destination: DestinationType::Home },
            ]);
        }
        
        schedule
    }
    
    pub fn get_current_schedule_item(&self, time_of_day: f32) -> &ScheduleItem {
        let mut current_item = &self.daily_schedule[0];
        
        for item in &self.daily_schedule {
            if time_of_day >= item.time {
                current_item = item;
            } else {
                break;
            }
        }
        
        current_item
    }
    
    pub fn should_seek_medical_care(&self) -> bool {
        matches!(self.status, DiseaseStatus::Infected) &&
        self.seeks_medical_care &&
        self.days_infected >= self.days_before_seeking_care &&
        !self.is_at_hospital
    }
    
    pub fn calculate_death_probability(&self, params: &SimulationParameters) -> f32 {
        if !matches!(self.status, DiseaseStatus::Infected) {
            return 0.0;
        }
        
        let base_fatality_rate = params.base_fatality_rate / 100.0;
        
        // Age-based mortality multiplier
        let age_multiplier = if self.age < 1 {
            3.0
        } else if self.age < 5 {
            1.5
        } else if self.age >= 65 {
            5.0
        } else if self.age >= 80 {
            10.0
        } else {
            1.0
        };
        
        // Comorbidity multiplier
        let mut comorbidity_multiplier = 1.0;
        for comorbidity in &self.comorbidities {
            comorbidity_multiplier *= match comorbidity {
                Comorbidity::Diabetes => 2.0,
                Comorbidity::Hypertension => 1.8,
                Comorbidity::HIV => 3.0,
                Comorbidity::Tuberculosis => 2.5,
            };
        }
        
        // Genetic susceptibility
        let genetic_multiplier = 0.5 + self.genetic_susceptibility;
        
        // Disease progression
        let progression_multiplier = if self.days_infected > 14 {
            2.0
        } else if self.days_infected > 7 {
            1.5
        } else {
            1.0
        };
        
        // Healthcare access
        let healthcare_multiplier = if self.is_at_hospital {
            0.3 // 70% reduction in mortality at hospital
        } else if self.seeks_medical_care && self.days_infected >= self.days_before_seeking_care {
            0.6 // 40% reduction if seeking care
        } else if self.is_urban {
            0.7
        } else {
            1.3
        };
        
        let final_probability = base_fatality_rate * 
            age_multiplier * 
            comorbidity_multiplier * 
            genetic_multiplier * 
            progression_multiplier * 
            healthcare_multiplier;
        
        // Daily probability
        final_probability / 30.0
    }
    
    pub fn infect(&mut self, recovery_time: u32, params: &SimulationParameters) {
        if matches!(self.status, DiseaseStatus::Susceptible) && !self.is_vaccinated {
            self.status = DiseaseStatus::Infected;
            self.days_infected = 0;
            self.incubation_time = params.incubation_period;
            self.infectious_time = 0;
            self.recovery_time = recovery_time as f32 * (1.0 + self.rng.gen::<f32>() * 0.5);
            
            // Determine transmission mode
            let mut possible_modes = Vec::new();
            if params.airborne_transmission { possible_modes.push(TransmissionMode::Airborne); }
            if params.contact_transmission { possible_modes.push(TransmissionMode::Contact); }
            if params.vector_transmission { possible_modes.push(TransmissionMode::Vector); }
            if params.waterborne_transmission { possible_modes.push(TransmissionMode::Waterborne); }
            if params.sexual_transmission { possible_modes.push(TransmissionMode::Sexual); }
            
            if !possible_modes.is_empty() {
                self.transmission_mode = Some(possible_modes[self.rng.gen_range(0..possible_modes.len())].clone());
            }
            
            if matches!(self.infection_severity, InfectionSeverity::Severe) {
                self.recovery_time *= 1.5;
            }
        }
    }
    
    pub fn recover(&mut self, current_day: u32) {
        if matches!(self.status, DiseaseStatus::Infected) {
            self.status = DiseaseStatus::Recovered;
            self.immunity_start_date = Some(current_day);
            self.days_infected = 0;
            
            // Leave hospital if there
            if self.is_at_hospital {
                self.is_at_hospital = false;
                self.hospital_stay = 0;
            }
        }
    }
    
    pub fn check_immunity_expiration(&mut self, current_day: u32, immunity_duration: u32) -> bool {
        if matches!(self.status, DiseaseStatus::Recovered) {
            if let Some(immunity_start) = self.immunity_start_date {
                if current_day - immunity_start >= immunity_duration {
                    self.status = DiseaseStatus::Susceptible;
                    self.immunity_start_date = None;
                    return true;
                }
            }
        }
        false
    }
    
    pub fn get_transmission_probability(&mut self, target: &Agent, params: &SimulationParameters) -> f32 {
        let mut probability = params.transmission_rate;
        
        // Apply genetic susceptibility
        probability *= (self.genetic_susceptibility + target.genetic_susceptibility) / 2.0;
        
        // Apply transmission mode modifiers
        if let Some(ref mode) = self.transmission_mode {
            probability *= match mode {
                TransmissionMode::Airborne => 1.2,
                TransmissionMode::Contact => 1.1,
                TransmissionMode::Vector => 0.8,
                TransmissionMode::Waterborne => 0.9,
                TransmissionMode::Sexual => 0.3,
            };
        }
        
        // Apply intervention effects
        if self.is_wearing_mask || target.is_wearing_mask {
            probability *= 0.4;
        }
        if self.is_social_distancing || target.is_social_distancing {
            probability *= 0.6;
        }
        if target.is_vaccinated {
            probability *= 0.2;
        }
        if target.is_quarantined {
            probability *= 0.1;
        }
        
        // Environmental factors
        probability *= 1.0 + params.environmental_factor * (self.rng.gen::<f32>() - 0.5);
        
        probability.max(0.0).min(1.0)
    }
    
    pub fn update_position(&mut self, time_of_day: f32, mobility_factor: f32) {
        // Skip movement for deceased agents
        if matches!(self.status, DiseaseStatus::Deceased) {
            return;
        }
        
        // Get schedule info separately to avoid borrowing conflicts
        let (activity, destination_type) = {
            let schedule_item = self.get_current_schedule_item(time_of_day);
            (schedule_item.activity.clone(), schedule_item.destination.clone())
        };
        
        // Calculate target destination
        let target_destination = match destination_type {
            DestinationType::Home => self.home_location.clone(),
            DestinationType::Work => self.work_location.clone().unwrap_or(self.home_location.clone()),
            DestinationType::School => self.school_location.clone().unwrap_or(self.home_location.clone()),
            DestinationType::Hospital => self.home_location.clone(), // Will be updated by hospital logic
            DestinationType::Community => {
                // Generate random community location
                let distance = if self.is_urban { 0.03 } else { 0.02 };
                Position {
                    lat: self.home_location.lat + (self.rng.gen::<f64>() - 0.5) * distance,
                    lng: self.home_location.lng + (self.rng.gen::<f64>() - 0.5) * distance,
                }
            }
        };
        
        // Simple movement towards destination
        let dx = target_destination.lat - self.position.lat;
        let dy = target_destination.lng - self.position.lng;
        let distance = (dx * dx + dy * dy).sqrt();
        
        if distance > 0.0001 {
            let speed = self.speed * (mobility_factor as f64);
            
            // Speed modifiers
            let mut speed_multiplier = 1.0;
            
            // Slower at night
            if time_of_day < 6.0 || time_of_day > 22.0 {
                speed_multiplier *= 0.3;
            }
            
            // Faster when traveling
            if matches!(activity, Activity::Traveling) {
                speed_multiplier *= 1.5;
            }
            
            // Slower for elderly
            if self.age > 65 {
                speed_multiplier *= 0.7;
            }
            
            // Slower when sick
            if matches!(self.status, DiseaseStatus::Infected) {
                speed_multiplier *= 0.8;
            }
            
            let actual_speed = speed * speed_multiplier;
            
            self.position.lat += (dx / distance) * actual_speed;
            self.position.lng += (dy / distance) * actual_speed;
        }
        
        // Update current activity
        self.current_activity = activity;
        self.destination_type = destination_type;
    }
    
    pub fn to_state(&self) -> AgentState {
        let color = match self.status {
            DiseaseStatus::Deceased => "#1F2937".to_string(),
            _ if self.is_at_hospital => "#8B5CF6".to_string(),
            DiseaseStatus::Infected => "#EF4444".to_string(),
            DiseaseStatus::Recovered => "#10B981".to_string(),
            DiseaseStatus::Vaccinated => "#F59E0B".to_string(),
            DiseaseStatus::Susceptible => "#3B82F6".to_string(),
        };
        
        AgentState {
            id: self.id,
            position: self.position.clone(),
            age: self.age,
            constituency: self.constituency.clone(),
            is_urban: self.is_urban,
            status: self.status.clone(),
            days_infected: self.days_infected,
            is_at_hospital: self.is_at_hospital,
            seeks_medical_care: self.seeks_medical_care,
            vaccine_willingness: self.vaccine_willingness,
            is_vaccinated: self.is_vaccinated,
            immunity_start_date: self.immunity_start_date,
            color,
            activity: self.current_activity.clone(),
            destination_type: self.destination_type.clone(),
        }
    }
}

impl Hospital {
    pub fn new(
        id: usize,
        name: String,
        position: Position,
        constituency: String,
        is_urban: bool,
    ) -> Self {
        let capacity = if is_urban { 200 + (Math::random() * 50.0) as u32 } else { 50 + (Math::random() * 50.0) as u32 };
        let level = if is_urban { HospitalLevel::Referral } else { HospitalLevel::District };
        let staff_count = capacity / 10;
        let vaccines_available = capacity / 2;
        
        Self {
            id,
            name,
            position,
            constituency,
            capacity,
            current_patients: 0,
            total_treated: 0,
            vaccines_available,
            vaccines_administered: 0,
            is_urban,
            level,
            staff_count,
        }
    }
    
    pub fn admit_patient(&mut self) -> bool {
        if self.current_patients < self.capacity {
            self.current_patients += 1;
            self.total_treated += 1;
            true
        } else {
            false
        }
    }
    
    pub fn discharge_patient(&mut self) {
        if self.current_patients > 0 {
            self.current_patients -= 1;
        }
    }
    
    pub fn administer_vaccine(&mut self) -> bool {
        if self.vaccines_available > 0 {
            self.vaccines_available -= 1;
            self.vaccines_administered += 1;
            true
        } else {
            false
        }
    }
    
    pub fn restock_vaccines(&mut self, amount: u32) {
        self.vaccines_available += amount;
    }
}

#[wasm_bindgen]
pub struct Simulation {
    agents: Vec<Agent>,
    hospitals: Vec<Hospital>,
    day: u32,
    current_step: u32,
    steps_per_day: u32,
    parameters: SimulationParameters,
    rng: ChaCha8Rng,
}

#[wasm_bindgen]
impl Simulation {
    #[wasm_bindgen(constructor)]
    pub fn new(population_size: usize, initial_infected: usize) -> Simulation {
        console_log!("Initializing Rust simulation with {} agents", population_size);
        
        let mut rng = ChaCha8Rng::from_entropy();
        let mut agents = Vec::with_capacity(population_size);
        let mut hospitals = Vec::new();
        
        // Create hospitals (simplified - one per major constituency)
        let major_constituencies = vec![
            ("Nairobi", -1.286389, 36.817223, true),
            ("Kiambu", -1.1714, 36.8355, true),
            ("Nakuru", -0.3031, 36.08, true),
            ("Mombasa", -4.0435, 39.6682, true),
            ("Kisumu", -0.1022, 34.7617, true),
        ];
        
        for (i, (name, lat, lng, is_urban)) in major_constituencies.iter().enumerate() {
            let hospital = Hospital::new(
                i,
                format!("{} General Hospital", name),
                Position { lat: *lat, lng: *lng },
                name.to_string(),
                *is_urban,
            );
            hospitals.push(hospital);
        }
        
        // Create agents
        for i in 0..population_size {
            let age = Self::generate_age(&mut rng);
            let is_urban = rng.gen::<f32>() < 0.278; // 27.8% urban
            
            // Random position within Kenya bounds
            let lat = -4.7 + rng.gen::<f64>() * (4.7 - (-4.7));
            let lng = 33.9 + rng.gen::<f64>() * (41.9 - 33.9);
            
            let constituency = major_constituencies[rng.gen_range(0..major_constituencies.len())].0.to_string();
            
            let agent = Agent::new(i, lat, lng, age, constituency, is_urban, rng.gen());
            agents.push(agent);
        }
        
        // Infect initial agents
        for _ in 0..initial_infected {
            let index = rng.gen_range(0..agents.len());
            agents[index].infect(14, &SimulationParameters::default());
        }
        
        Simulation {
            agents,
            hospitals,
            day: 0,
            current_step: 0,
            steps_per_day: 144, // 10-minute steps
            parameters: SimulationParameters::default(),
            rng,
        }
    }
    
    fn generate_age(rng: &mut ChaCha8Rng) -> u8 {
        // Kenya age distribution (simplified)
        let age_groups = vec![
            (4, 14.3), (9, 13.1), (14, 12.1), (19, 10.6), (24, 9.1),
            (29, 7.9), (34, 6.7), (39, 5.7), (44, 4.7), (49, 3.8),
            (54, 3.1), (59, 2.4), (64, 1.9), (69, 1.4), (74, 1.0),
            (79, 0.7), (84, 0.4), (89, 0.2), (94, 0.1), (99, 0.1),
        ];
        
        let random = rng.gen::<f32>() * 100.0;
        let mut cumulative = 0.0;
        
        for (max_age, percentage) in age_groups {
            cumulative += percentage;
            if random <= cumulative {
                let min_age = if max_age <= 4 { 0 } else { max_age - 4 };
                return rng.gen_range(min_age..=max_age);
            }
        }
        
        30 // Default
    }
    
    #[wasm_bindgen]
    pub fn update(&mut self) {
        self.current_step += 1;
        
        let new_day = self.current_step / self.steps_per_day;
        let day_changed = new_day > self.day;
        self.day = new_day;
        
        let time_of_day = (self.current_step % self.steps_per_day) as f32 * 24.0 / self.steps_per_day as f32;
        
        // Update agents
        for i in 0..self.agents.len() {
            // Skip deceased agents
            if matches!(self.agents[i].status, DiseaseStatus::Deceased) {
                continue;
            }
            
            // Daily disease progression
            if day_changed && matches!(self.agents[i].status, DiseaseStatus::Infected) {
                self.agents[i].days_infected += 1;
                
                // Check for death
                let death_prob = self.agents[i].calculate_death_probability(&self.parameters);
                if self.rng.gen::<f32>() < death_prob {
                    self.agents[i].status = DiseaseStatus::Deceased;
                    if self.agents[i].is_at_hospital {
                        if let Some(hospital_id) = self.agents[i].nearest_hospital_id {
                            self.hospitals[hospital_id].discharge_patient();
                        }
                        self.agents[i].is_at_hospital = false;
                    }
                    continue;
                }
                
                // Check for recovery
                if self.agents[i].days_infected as f32 >= self.agents[i].recovery_time {
                    self.agents[i].recover(self.day);
                    if self.agents[i].is_at_hospital {
                        if let Some(hospital_id) = self.agents[i].nearest_hospital_id {
                            self.hospitals[hospital_id].discharge_patient();
                        }
                        self.agents[i].is_at_hospital = false;
                    }
                }
                
                // Hospital admission logic
                if self.agents[i].should_seek_medical_care() && !self.agents[i].is_at_hospital {
                    self.try_admit_to_hospital(i);
                }
            }
            
            // Check immunity expiration
            if day_changed {
                self.agents[i].check_immunity_expiration(self.day, self.parameters.immunity_duration);
            }
            
            // Apply interventions
            self.agents[i].is_social_distancing = self.parameters.social_distancing;
            self.agents[i].is_wearing_mask = self.parameters.mask_wearing;
            self.agents[i].is_quarantined = self.parameters.quarantine && matches!(self.agents[i].status, DiseaseStatus::Infected);
            
            // Update position
            self.agents[i].update_position(time_of_day, self.parameters.mobility);
        }
        
        // Disease transmission (every few steps for performance)
        if self.current_step % 5 == 0 {
            self.spread_disease();
        }
        
        // Hospital restocking (daily)
        if day_changed {
            for hospital in &mut self.hospitals {
                if self.rng.gen::<f32>() < 0.1 { // 10% chance per day
                    hospital.restock_vaccines(hospital.capacity / 5);
                }
            }
        }
    }
    
    fn calculate_transmission_probability(
        infected_genetic_susceptibility: f32,
        infected_transmission_mode: Option<&TransmissionMode>,
        infected_wearing_mask: bool,
        infected_social_distancing: bool,
        target: &Agent,
        params: &SimulationParameters,
        rng: &mut ChaCha8Rng,
    ) -> f32 {
        let mut probability = params.transmission_rate;
        
        // Apply genetic susceptibility
        probability *= (infected_genetic_susceptibility + target.genetic_susceptibility) / 2.0;
        
        // Apply transmission mode modifiers
        if let Some(mode) = infected_transmission_mode {
            probability *= match mode {
                TransmissionMode::Airborne => 1.2,
                TransmissionMode::Contact => 1.1,
                TransmissionMode::Vector => 0.8,
                TransmissionMode::Waterborne => 0.9,
                TransmissionMode::Sexual => 0.3,
            };
        }
        
        // Apply intervention effects
        if infected_wearing_mask || target.is_wearing_mask {
            probability *= 0.4;
        }
        if infected_social_distancing || target.is_social_distancing {
            probability *= 0.6;
        }
        if target.is_vaccinated {
            probability *= 0.2;
        }
        if target.is_quarantined {
            probability *= 0.1;
        }
        
        // Environmental factors
        probability *= 1.0 + params.environmental_factor * (rng.gen::<f32>() - 0.5);
        
        probability.max(0.0).min(1.0)
    }
    
    fn try_admit_to_hospital(&mut self, agent_index: usize) {
        // Find nearest hospital
        let agent_pos = &self.agents[agent_index].position;
        let mut nearest_hospital_id = None;
        let mut min_distance = f64::INFINITY;
        
        for (i, hospital) in self.hospitals.iter().enumerate() {
            let distance = ((agent_pos.lat - hospital.position.lat).powi(2) + 
                           (agent_pos.lng - hospital.position.lng).powi(2)).sqrt();
            if distance < min_distance {
                min_distance = distance;
                nearest_hospital_id = Some(i);
            }
        }
        
        if let Some(hospital_id) = nearest_hospital_id {
            if self.hospitals[hospital_id].admit_patient() {
                self.agents[agent_index].is_at_hospital = true;
                self.agents[agent_index].nearest_hospital_id = Some(hospital_id);
                self.agents[agent_index].hospital_treatment_days = self.rng.gen_range(3..=7);
                // Improve recovery with medical care
                self.agents[agent_index].recovery_time *= 0.7;
            }
        }
    }
    
    fn spread_disease(&mut self) {
        let mut new_infections = Vec::new();
        
        for i in 0..self.agents.len() {
            if !matches!(self.agents[i].status, DiseaseStatus::Infected) {
                continue;
            }
            
            let infected_pos = self.agents[i].position.clone();
            let infected_agent_data = (
                self.agents[i].genetic_susceptibility,
                self.agents[i].transmission_mode.clone(),
                self.agents[i].is_wearing_mask,
                self.agents[i].is_social_distancing
            );
            
            for j in 0..self.agents.len() {
                if i == j || !matches!(self.agents[j].status, DiseaseStatus::Susceptible) {
                    continue;
                }
                
                // Check proximity (simplified)
                let distance = ((infected_pos.lat - self.agents[j].position.lat).powi(2) + 
                               (infected_pos.lng - self.agents[j].position.lng).powi(2)).sqrt();
                
                if distance < 0.01 { // Within transmission range
                    let transmission_prob = Self::calculate_transmission_probability(
                        infected_agent_data.0,
                        infected_agent_data.1.as_ref(),
                        infected_agent_data.2,
                        infected_agent_data.3,
                        &self.agents[j],
                        &self.parameters,
                        &mut self.rng,
                    );
                    if self.rng.gen::<f32>() < transmission_prob {
                        new_infections.push(j);
                    }
                }
            }
        }
        
        // Apply new infections
        for agent_index in new_infections {
            self.agents[agent_index].infect(self.parameters.recovery_time, &self.parameters);
        }
    }
    
    #[wasm_bindgen]
    pub fn get_agents(&self) -> JsValue {
        let agent_states: Vec<AgentState> = self.agents.iter().map(|a| a.to_state()).collect();
        serde_wasm_bindgen::to_value(&agent_states).unwrap()
    }
    
    #[wasm_bindgen]
    pub fn get_hospitals(&self) -> JsValue {
        serde_wasm_bindgen::to_value(&self.hospitals).unwrap()
    }
    
    #[wasm_bindgen]
    pub fn get_status_counts(&self) -> JsValue {
        let mut counts = HashMap::new();
        counts.insert("susceptible", 0u32);
        counts.insert("infected", 0u32);
        counts.insert("recovered", 0u32);
        counts.insert("vaccinated", 0u32);
        counts.insert("deceased", 0u32);
        counts.insert("hospitalized", 0u32);
        
        for agent in &self.agents {
            match agent.status {
                DiseaseStatus::Susceptible => *counts.get_mut("susceptible").unwrap() += 1,
                DiseaseStatus::Infected => *counts.get_mut("infected").unwrap() += 1,
                DiseaseStatus::Recovered => *counts.get_mut("recovered").unwrap() += 1,
                DiseaseStatus::Vaccinated => *counts.get_mut("vaccinated").unwrap() += 1,
                DiseaseStatus::Deceased => *counts.get_mut("deceased").unwrap() += 1,
            }
            
            if agent.is_at_hospital {
                *counts.get_mut("hospitalized").unwrap() += 1;
            }
        }
        
        serde_wasm_bindgen::to_value(&counts).unwrap()
    }
    
    #[wasm_bindgen]
    pub fn get_day(&self) -> u32 {
        self.day
    }
    
    #[wasm_bindgen]
    pub fn get_time_of_day(&self) -> f32 {
        (self.current_step % self.steps_per_day) as f32 * 24.0 / self.steps_per_day as f32
    }
    
    #[wasm_bindgen]
    pub fn update_parameters(&mut self, params_js: JsValue) {
        if let Ok(params) = serde_wasm_bindgen::from_value::<SimulationParameters>(params_js) {
            self.parameters = params;
        }
    }
}
