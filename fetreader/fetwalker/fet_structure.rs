use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Fet {
    #[serde(rename = "@version")]
    pub version: String,
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Institution_Name")]
    pub institution_name: String,
    #[serde(rename = "Comments")]
    pub comments: String,
    #[serde(rename = "Days_List")]
    pub days_list: DaysList,
    #[serde(rename = "Hours_List")]
    pub hours_list: HoursList,
    #[serde(rename = "Subjects_List")]
    pub subjects_list: SubjectsList,
    #[serde(rename = "Activity_Tags_List")]
    pub activity_tags_list: ActivityTagsList,
    #[serde(rename = "Teachers_List")]
    pub teachers_list: TeachersList,
    #[serde(rename = "Students_List")]
    pub students_list: StudentsList,
    #[serde(rename = "Activities_List")]
    pub activities_list: ActivitiesList,
    #[serde(rename = "Buildings_List")]
    pub buildings_list: Option<BuildingsList>,
    #[serde(rename = "Rooms_List")]
    pub rooms_list: RoomsList,
    #[serde(rename = "Time_Constraints_List")]
    pub time_constraints_list: TimeConstraintsList,
    #[serde(rename = "Space_Constraints_List")]
    pub space_constraints_list: SpaceConstraintsList,
    #[serde(rename = "Mode")]
    pub mode: Option<String>,
    #[serde(rename = "Timetable_Generation_Options_List")]
    pub timetable_generation_options_list: Option<TimetableGenerationOptionsList>,
    #[serde(rename = "Number_of_Terms")]
    pub number_of_terms: Option<String>,
    #[serde(rename = "Number_of_Days_Per_Term")]
    pub number_of_days_per_term: Option<String>,
    #[serde(rename = "Real_Days_List")]
    pub real_days_list: Option<RealDaysList>,
    #[serde(rename = "Real_Hours_List")]
    pub real_hours_list: Option<RealHoursList>,
    #[serde(rename = "Exception_Teachers_One_Day_List")]
    pub exception_teachers_one_day_list: Option<ExceptionTeachersOneDayList>,
    #[serde(rename = "Exception_Teachers_Two_Days_List")]
    pub exception_teachers_two_days_list: Option<ExceptionTeachersTwoDaysList>,
    #[serde(rename = "Exception_Teachers_Three_Days_List")]
    pub exception_teachers_three_days_list: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct DaysList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Number_of_Days")]
    pub number_of_days: String,
    #[serde(rename = "Day")]
    pub day: Vec<FetDaysListDay>,
}

#[derive(Serialize, Deserialize)]
pub struct FetDaysListDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct HoursList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Number_of_Hours")]
    pub number_of_hours: String,
    #[serde(rename = "Hour")]
    pub hour: Vec<FetHoursListHour>,
}

#[derive(Serialize, Deserialize)]
pub struct FetHoursListHour {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct SubjectsList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Subject")]
    pub subject: Vec<SubjectsListSubject>,
}

#[derive(Serialize, Deserialize)]
pub struct SubjectsListSubject {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<String>,
    #[serde(rename = "Code")]
    pub code: Option<SubjectCode>,
}

#[derive(Serialize, Deserialize)]
pub struct SubjectCode {
}

#[derive(Serialize, Deserialize)]
pub struct ActivityTagsList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: Option<Vec<ActivityTagsListActivityTag>>,
}

#[derive(Serialize, Deserialize)]
pub struct ActivityTagsListActivityTag {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Printable")]
    pub printable: Option<String>,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<ActivityTagLongName>,
    #[serde(rename = "Code")]
    pub code: Option<ActivityTagCode>,
}

#[derive(Serialize, Deserialize)]
pub struct ActivityTagLongName {
}

#[derive(Serialize, Deserialize)]
pub struct ActivityTagCode {
}

#[derive(Serialize, Deserialize)]
pub struct TeachersList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Teacher")]
    pub teacher: Option<Vec<TeachersListTeacher>>,
}

#[derive(Serialize, Deserialize)]
pub struct TeachersListTeacher {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<String>,
    #[serde(rename = "Code")]
    pub code: Option<TeacherCode>,
    #[serde(rename = "Target_Number_of_Hours")]
    pub target_number_of_hours: Option<String>,
    #[serde(rename = "Qualified_Subjects")]
    pub qualified_subjects: Option<QualifiedSubjects>,
    #[serde(rename = "Comments")]
    pub comments: Option<TeacherComments>,
    #[serde(rename = "Mornings_Afternoons_Behavior")]
    pub mornings_afternoons_behavior: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct TeacherCode {
}

#[derive(Serialize, Deserialize)]
pub struct QualifiedSubjects {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Qualified_Subject")]
    pub qualified_subject: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
pub struct TeacherComments {
}

#[derive(Serialize, Deserialize)]
pub struct StudentsList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Year")]
    pub year: Option<Vec<Year>>,
}

#[derive(Serialize, Deserialize)]
pub struct Year {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Number_of_Students")]
    pub number_of_students: Option<String>,
    #[serde(rename = "Comments")]
    pub comments: Option<YearComments>,
    #[serde(rename = "Group")]
    pub group: Option<Vec<Group>>,
    #[serde(rename = "Number_of_Categories")]
    pub number_of_categories: Option<String>,
    #[serde(rename = "Separator")]
    pub separator: Option<String>,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<String>,
    #[serde(rename = "Code")]
    pub code: Option<YearCode>,
    #[serde(rename = "Category")]
    pub category: Option<Vec<Category>>,
    #[serde(rename = "First_Category_Is_Permanent")]
    pub first_category_is_permanent: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct YearComments {
}

#[derive(Serialize, Deserialize)]
pub struct Group {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Number_of_Students")]
    pub number_of_students: Option<String>,
    #[serde(rename = "Comments")]
    pub comments: Option<GroupComments>,
    #[serde(rename = "Subgroup")]
    pub subgroup: Option<Vec<Subgroup>>,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<GroupLongName>,
    #[serde(rename = "Code")]
    pub code: Option<GroupCode>,
}

#[derive(Serialize, Deserialize)]
pub struct GroupComments {
}

#[derive(Serialize, Deserialize)]
pub struct Subgroup {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Number_of_Students")]
    pub number_of_students: Option<String>,
    #[serde(rename = "Comments")]
    pub comments: Option<SubgroupComments>,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<SubgroupLongName>,
    #[serde(rename = "Code")]
    pub code: Option<SubgroupCode>,
}

#[derive(Serialize, Deserialize)]
pub struct SubgroupComments {
}

#[derive(Serialize, Deserialize)]
pub struct SubgroupLongName {
}

#[derive(Serialize, Deserialize)]
pub struct SubgroupCode {
}

#[derive(Serialize, Deserialize)]
pub struct GroupLongName {
}

#[derive(Serialize, Deserialize)]
pub struct GroupCode {
}

#[derive(Serialize, Deserialize)]
pub struct YearCode {
}

#[derive(Serialize, Deserialize)]
pub struct Category {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Number_of_Divisions")]
    pub number_of_divisions: String,
    #[serde(rename = "Division")]
    pub division: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ActivitiesList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Activity")]
    pub activity: Vec<Activity>,
}

#[derive(Serialize, Deserialize)]
pub struct Activity {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Subject")]
    pub subject: String,
    #[serde(rename = "Students")]
    pub students: Option<Vec<String>>,
    #[serde(rename = "Duration")]
    pub duration: String,
    #[serde(rename = "Total_Duration")]
    pub total_duration: String,
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Activity_Group_Id")]
    pub activity_group_id: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: Option<Vec<String>>,
    #[serde(rename = "Teacher")]
    pub teacher: Option<Vec<String>>,
    #[serde(rename = "Number_Of_Students")]
    pub number_of_students: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct BuildingsList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Building")]
    pub building: Option<Vec<BuildingsListBuilding>>,
}

#[derive(Serialize, Deserialize)]
pub struct BuildingsListBuilding {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Comments")]
    pub comments: Option<BuildingComments>,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<BuildingLongName>,
    #[serde(rename = "Code")]
    pub code: Option<BuildingCode>,
}

#[derive(Serialize, Deserialize)]
pub struct BuildingComments {
}

#[derive(Serialize, Deserialize)]
pub struct BuildingLongName {
}

#[derive(Serialize, Deserialize)]
pub struct BuildingCode {
}

#[derive(Serialize, Deserialize)]
pub struct RoomsList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Room")]
    pub room: Option<Vec<RoomsListRoom>>,
}

#[derive(Serialize, Deserialize)]
pub struct RoomsListRoom {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Long_Name")]
    pub long_name: Option<String>,
    #[serde(rename = "Code")]
    pub code: Option<RoomCode>,
    #[serde(rename = "Building")]
    pub building: Option<String>,
    #[serde(rename = "Capacity")]
    pub capacity: String,
    #[serde(rename = "Virtual")]
    pub room_virtual: Option<String>,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
    #[serde(rename = "Number_of_Sets_of_Real_Rooms")]
    pub number_of_sets_of_real_rooms: Option<String>,
    #[serde(rename = "Set_of_Real_Rooms")]
    pub set_of_real_rooms: Option<Vec<SetOfRealRooms>>,
}

#[derive(Serialize, Deserialize)]
pub struct RoomCode {
}

#[derive(Serialize, Deserialize)]
pub struct SetOfRealRooms {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Number_of_Real_Rooms")]
    pub number_of_real_rooms: String,
    #[serde(rename = "Real_Room")]
    pub real_room: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct TimeConstraintsList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "ConstraintBasicCompulsoryTime")]
    pub constraint_basic_compulsory_time: ConstraintBasicCompulsoryTime,
    #[serde(rename = "ConstraintActivitiesNotOverlapping")]
    pub constraint_activities_not_overlapping: Option<Vec<ConstraintActivitiesNotOverlapping>>,
    #[serde(rename = "ConstraintActivitiesSameStartingDay")]
    pub constraint_activities_same_starting_day: Option<Vec<ConstraintActivitiesSameStartingDay>>,
    #[serde(rename = "ConstraintActivitiesPreferredStartingTimes")]
    pub constraint_activities_preferred_starting_times: Option<Vec<ConstraintActivitiesPreferredStartingTimes>>,
    #[serde(rename = "ConstraintActivityTagsNotOverlapping")]
    pub constraint_activity_tags_not_overlapping: Option<Vec<ConstraintActivityTagsNotOverlapping>>,
    #[serde(rename = "ConstraintActivitiesMaxSimultaneousInSelectedTimeSlots")]
    pub constraint_activities_max_simultaneous_in_selected_time_slots: Option<Vec<ConstraintActivitiesMaxSimultaneousInSelectedTimeSlots>>,
    #[serde(rename = "ConstraintActivitiesOccupyMaxTimeSlotsFromSelection")]
    pub constraint_activities_occupy_max_time_slots_from_selection: Option<Vec<ConstraintActivitiesOccupyMaxTimeSlotsFromSelection>>,
    #[serde(rename = "ConstraintBreakTimes")]
    pub constraint_break_times: Option<ConstraintBreakTimes>,
    #[serde(rename = "ConstraintActivitiesMinSimultaneousInSelectedTimeSlots")]
    pub constraint_activities_min_simultaneous_in_selected_time_slots: Option<Vec<ConstraintActivitiesMinSimultaneousInSelectedTimeSlots>>,
    #[serde(rename = "ConstraintMaxTotalActivitiesFromSetInSelectedTimeSlots")]
    pub constraint_max_total_activities_from_set_in_selected_time_slots: Option<ConstraintMaxTotalActivitiesFromSetInSelectedTimeSlots>,
    #[serde(rename = "ConstraintActivityPreferredStartingTime")]
    pub constraint_activity_preferred_starting_time: Option<Vec<ConstraintActivityPreferredStartingTime>>,
    #[serde(rename = "ConstraintActivityPreferredStartingTimes")]
    pub constraint_activity_preferred_starting_times: Option<Vec<ConstraintActivityPreferredStartingTimes>>,
    #[serde(rename = "ConstraintTeacherNotAvailableTimes")]
    pub constraint_teacher_not_available_times: Option<Vec<ConstraintTeacherNotAvailableTimes>>,
    #[serde(rename = "ConstraintTeacherMinHoursDaily")]
    pub constraint_teacher_min_hours_daily: Option<Vec<ConstraintTeacherMinHoursDaily>>,
    #[serde(rename = "ConstraintStudentsSetNotAvailableTimes")]
    pub constraint_students_set_not_available_times: Option<Vec<ConstraintStudentsSetNotAvailableTimes>>,
    #[serde(rename = "ConstraintStudentsSetMinHoursDaily")]
    pub constraint_students_set_min_hours_daily: Option<Vec<ConstraintStudentsSetMinHoursDaily>>,
    #[serde(rename = "ConstraintStudentsSetMaxGapsPerWeek")]
    pub constraint_students_set_max_gaps_per_week: Option<Vec<ConstraintStudentsSetMaxGapsPerWeek>>,
    #[serde(rename = "ConstraintTwoActivitiesOrderedIfSameDay")]
    pub constraint_two_activities_ordered_if_same_day: Option<Vec<ConstraintTwoActivitiesOrderedIfSameDay>>,
    #[serde(rename = "ConstraintMinDaysBetweenActivities")]
    pub constraint_min_days_between_activities: Option<Vec<ConstraintMinDaysBetweenActivities>>,
    #[serde(rename = "ConstraintActivitiesSameStartingTime")]
    pub constraint_activities_same_starting_time: Option<Vec<ConstraintActivitiesSameStartingTime>>,
    #[serde(rename = "ConstraintStudentsSetMinGapsBetweenOrderedPairOfActivityTags")]
    pub constraint_students_set_min_gaps_between_ordered_pair_of_activity_tags: Option<Vec<ConstraintStudentsSetMinGapsBetweenOrderedPairOfActivityTags>>,
    #[serde(rename = "ConstraintTeacherMaxGapsPerDay")]
    pub constraint_teacher_max_gaps_per_day: Option<Vec<ConstraintTeacherMaxGapsPerDay>>,
    #[serde(rename = "ConstraintStudentsSetMaxGapsPerDay")]
    pub constraint_students_set_max_gaps_per_day: Option<Vec<ConstraintStudentsSetMaxGapsPerDay>>,
    #[serde(rename = "ConstraintStudentsSetMaxHoursDaily")]
    pub constraint_students_set_max_hours_daily: Option<Vec<ConstraintStudentsSetMaxHoursDaily>>,
    #[serde(rename = "ConstraintStudentsSetIntervalMaxDaysPerWeek")]
    pub constraint_students_set_interval_max_days_per_week: Option<Vec<ConstraintStudentsSetIntervalMaxDaysPerWeek>>,
    #[serde(rename = "ConstraintStudentsSetEarlyMaxBeginningsAtSecondHour")]
    pub constraint_students_set_early_max_beginnings_at_second_hour: Option<Vec<ConstraintStudentsSetEarlyMaxBeginningsAtSecondHour>>,
    #[serde(rename = "ConstraintStudentsSetMaxHoursDailyInInterval")]
    pub constraint_students_set_max_hours_daily_in_interval: Option<Vec<ConstraintStudentsSetMaxHoursDailyInInterval>>,
    #[serde(rename = "ConstraintTeacherMaxGapsPerWeek")]
    pub constraint_teacher_max_gaps_per_week: Option<Vec<ConstraintTeacherMaxGapsPerWeek>>,
    #[serde(rename = "ConstraintTeacherMaxHoursDailyInInterval")]
    pub constraint_teacher_max_hours_daily_in_interval: Option<Vec<ConstraintTeacherMaxHoursDailyInInterval>>,
    #[serde(rename = "ConstraintTeacherMaxHoursDaily")]
    pub constraint_teacher_max_hours_daily: Option<Vec<ConstraintTeacherMaxHoursDaily>>,
    #[serde(rename = "ConstraintTeachersMaxHoursContinuously")]
    pub constraint_teachers_max_hours_continuously: Option<Vec<ConstraintTeachersMaxHoursContinuously>>,
    #[serde(rename = "ConstraintMaxDaysBetweenActivities")]
    pub constraint_max_days_between_activities: Option<Vec<ConstraintMaxDaysBetweenActivities>>,
    #[serde(rename = "ConstraintActivitiesSameStartingHour")]
    pub constraint_activities_same_starting_hour: Option<Vec<ConstraintActivitiesSameStartingHour>>,
    #[serde(rename = "ConstraintStudentsMaxGapsPerWeek")]
    pub constraint_students_max_gaps_per_week: Option<ConstraintStudentsMaxGapsPerWeek>,
    #[serde(rename = "ConstraintTeachersMaxGapsPerWeek")]
    pub constraint_teachers_max_gaps_per_week: Option<ConstraintTeachersMaxGapsPerWeek>,
    #[serde(rename = "ConstraintTeachersMinHoursDaily")]
    pub constraint_teachers_min_hours_daily: Option<Vec<ConstraintTeachersMinHoursDaily>>,
    #[serde(rename = "ConstraintStudentsMinHoursDaily")]
    pub constraint_students_min_hours_daily: Option<ConstraintStudentsMinHoursDaily>,
    #[serde(rename = "ConstraintStudentsEarlyMaxBeginningsAtSecondHour")]
    pub constraint_students_early_max_beginnings_at_second_hour: Option<ConstraintStudentsEarlyMaxBeginningsAtSecondHour>,
    #[serde(rename = "ConstraintTeacherMaxHoursDailyRealDays")]
    pub constraint_teacher_max_hours_daily_real_days: Option<Vec<ConstraintTeacherMaxHoursDailyRealDays>>,
    #[serde(rename = "ConstraintTeachersMaxAfternoonsPerWeek")]
    pub constraint_teachers_max_afternoons_per_week: Option<ConstraintTeachersMaxAfternoonsPerWeek>,
    #[serde(rename = "ConstraintStudentsMinHoursPerMorning")]
    pub constraint_students_min_hours_per_morning: Option<ConstraintStudentsMinHoursPerMorning>,
    #[serde(rename = "ConstraintTeachersMaxZeroGapsPerAfternoon")]
    pub constraint_teachers_max_zero_gaps_per_afternoon: Option<ConstraintTeachersMaxZeroGapsPerAfternoon>,
    #[serde(rename = "ConstraintActivityEndsStudentsDay")]
    pub constraint_activity_ends_students_day: Option<Vec<ConstraintActivityEndsStudentsDay>>,
    #[serde(rename = "ConstraintStudentsMaxHoursDailyRealDays")]
    pub constraint_students_max_hours_daily_real_days: Option<ConstraintStudentsMaxHoursDailyRealDays>,
    #[serde(rename = "ConstraintTeacherActivityTagMaxHoursDailyRealDays")]
    pub constraint_teacher_activity_tag_max_hours_daily_real_days: Option<Vec<ConstraintTeacherActivityTagMaxHoursDailyRealDays>>,
    #[serde(rename = "ConstraintActivitiesMaxInATerm")]
    pub constraint_activities_max_in_aterm: Option<Vec<ConstraintActivitiesMaxInAterm>>,
    #[serde(rename = "ConstraintActivitiesOccupyMaxTerms")]
    pub constraint_activities_occupy_max_terms: Option<Vec<ConstraintActivitiesOccupyMaxTerms>>,
    #[serde(rename = "ConstraintActivitiesPreferredTimeSlots")]
    pub constraint_activities_preferred_time_slots: Option<Vec<ConstraintActivitiesPreferredTimeSlots>>,
    #[serde(rename = "ConstraintSubactivitiesPreferredStartingTimes")]
    pub constraint_subactivities_preferred_starting_times: Option<Vec<ConstraintSubactivitiesPreferredStartingTimes>>,
    #[serde(rename = "ConstraintSubactivitiesPreferredTimeSlots")]
    pub constraint_subactivities_preferred_time_slots: Option<Vec<ConstraintSubactivitiesPreferredTimeSlots>>,
    #[serde(rename = "ConstraintStudentsMaxGapsPerDay")]
    pub constraint_students_max_gaps_per_day: Option<ConstraintStudentsMaxGapsPerDay>,
    #[serde(rename = "ConstraintStudentsMaxSpanPerDay")]
    pub constraint_students_max_span_per_day: Option<ConstraintStudentsMaxSpanPerDay>,
    #[serde(rename = "ConstraintTeachersMaxThreeConsecutiveDays")]
    pub constraint_teachers_max_three_consecutive_days: Option<ConstraintTeachersMaxThreeConsecutiveDays>,
    #[serde(rename = "ConstraintStudentsSetActivityTagMaxHoursDailyRealDays")]
    pub constraint_students_set_activity_tag_max_hours_daily_real_days: Option<Vec<ConstraintStudentsSetActivityTagMaxHoursDailyRealDays>>,
    #[serde(rename = "ConstraintTeachersActivityTagMaxHoursDailyRealDays")]
    pub constraint_teachers_activity_tag_max_hours_daily_real_days: Option<ConstraintTeachersActivityTagMaxHoursDailyRealDays>,
    #[serde(rename = "ConstraintTeachersMaxHoursDailyRealDays")]
    pub constraint_teachers_max_hours_daily_real_days: Option<Vec<ConstraintTeachersMaxHoursDailyRealDays>>,
    #[serde(rename = "ConstraintTeachersMinRestingHoursBetweenMorningAndAfternoon")]
    pub constraint_teachers_min_resting_hours_between_morning_and_afternoon: Option<ConstraintTeachersMinRestingHoursBetweenMorningAndAfternoon>,
    #[serde(rename = "ConstraintStudentsAfternoonsEarlyMaxBeginningsAtSecondHour")]
    pub constraint_students_afternoons_early_max_beginnings_at_second_hour: Option<ConstraintStudentsAfternoonsEarlyMaxBeginningsAtSecondHour>,
    #[serde(rename = "ConstraintTeacherMaxHoursContinuously")]
    pub constraint_teacher_max_hours_continuously: Option<Vec<ConstraintTeacherMaxHoursContinuously>>,
    #[serde(rename = "ConstraintStudentsActivityTagMaxHoursDailyRealDays")]
    pub constraint_students_activity_tag_max_hours_daily_real_days: Option<Vec<ConstraintStudentsActivityTagMaxHoursDailyRealDays>>,
    #[serde(rename = "ConstraintTeacherMaxGapsPerRealDay")]
    pub constraint_teacher_max_gaps_per_real_day: Option<Vec<ConstraintTeacherMaxGapsPerRealDay>>,
    #[serde(rename = "ConstraintTeacherMaxDaysPerWeek")]
    pub constraint_teacher_max_days_per_week: Option<Vec<ConstraintTeacherMaxDaysPerWeek>>,
    #[serde(rename = "ConstraintActivityPreferredDay")]
    pub constraint_activity_preferred_day: Option<Vec<ConstraintActivityPreferredDay>>,
    #[serde(rename = "ConstraintActivitiesOccupyMinTimeSlotsFromSelection")]
    pub constraint_activities_occupy_min_time_slots_from_selection: Option<Vec<ConstraintActivitiesOccupyMinTimeSlotsFromSelection>>,
    #[serde(rename = "ConstraintTeacherMaxSpanPerRealDay")]
    pub constraint_teacher_max_span_per_real_day: Option<ConstraintTeacherMaxSpanPerRealDay>,
    #[serde(rename = "ConstraintTeacherAfternoonsEarlyMaxBeginningsAtSecondHour")]
    pub constraint_teacher_afternoons_early_max_beginnings_at_second_hour: Option<ConstraintTeacherAfternoonsEarlyMaxBeginningsAtSecondHour>,
    #[serde(rename = "ConstraintStudentsMaxMorningsPerWeek")]
    pub constraint_students_max_mornings_per_week: Option<ConstraintStudentsMaxMorningsPerWeek>,
    #[serde(rename = "ConstraintStudentsMaxDaysPerWeek")]
    pub constraint_students_max_days_per_week: Option<ConstraintStudentsMaxDaysPerWeek>,
    #[serde(rename = "ConstraintStudentsMaxAfternoonsPerWeek")]
    pub constraint_students_max_afternoons_per_week: Option<ConstraintStudentsMaxAfternoonsPerWeek>,
    #[serde(rename = "ConstraintStudentsMinRestingHoursBetweenMorningAndAfternoon")]
    pub constraint_students_min_resting_hours_between_morning_and_afternoon: Option<ConstraintStudentsMinRestingHoursBetweenMorningAndAfternoon>,
    #[serde(rename = "ConstraintTeacherMinRealDaysPerWeek")]
    pub constraint_teacher_min_real_days_per_week: Option<Vec<ConstraintTeacherMinRealDaysPerWeek>>,
    #[serde(rename = "ConstraintActivitiesEndStudentsDay")]
    pub constraint_activities_end_students_day: Option<Vec<ConstraintActivitiesEndStudentsDay>>,
    #[serde(rename = "ConstraintStudentsMaxThreeConsecutiveDays")]
    pub constraint_students_max_three_consecutive_days: Option<ConstraintStudentsMaxThreeConsecutiveDays>,
    #[serde(rename = "ConstraintTeacherMaxAfternoonsPerWeek")]
    pub constraint_teacher_max_afternoons_per_week: Option<Vec<ConstraintTeacherMaxAfternoonsPerWeek>>,
    #[serde(rename = "ConstraintTeacherActivityTagMinHoursDaily")]
    pub constraint_teacher_activity_tag_min_hours_daily: Option<Vec<ConstraintTeacherActivityTagMinHoursDaily>>,
    #[serde(rename = "ConstraintStudentsActivityTagMinHoursDaily")]
    pub constraint_students_activity_tag_min_hours_daily: Option<ConstraintStudentsActivityTagMinHoursDaily>,
    #[serde(rename = "ConstraintTeachersMaxGapsPerRealDay")]
    pub constraint_teachers_max_gaps_per_real_day: Option<ConstraintTeachersMaxGapsPerRealDay>,
    #[serde(rename = "ConstraintTeacherMaxZeroGapsPerAfternoon")]
    pub constraint_teacher_max_zero_gaps_per_afternoon: Option<ConstraintTeacherMaxZeroGapsPerAfternoon>,
    #[serde(rename = "ConstraintStudentsSetMaxMorningsPerWeek")]
    pub constraint_students_set_max_mornings_per_week: Option<ConstraintStudentsSetMaxMorningsPerWeek>,
    #[serde(rename = "ConstraintStudentsSetMaxAfternoonsPerWeek")]
    pub constraint_students_set_max_afternoons_per_week: Option<ConstraintStudentsSetMaxAfternoonsPerWeek>,
    #[serde(rename = "ConstraintTeacherMaxMorningsPerWeek")]
    pub constraint_teacher_max_mornings_per_week: Option<Vec<ConstraintTeacherMaxMorningsPerWeek>>,
    #[serde(rename = "ConstraintTeachersMaxGapsPerDay")]
    pub constraint_teachers_max_gaps_per_day: Option<ConstraintTeachersMaxGapsPerDay>,
    #[serde(rename = "ConstraintTeacherMaxRealDaysPerWeek")]
    pub constraint_teacher_max_real_days_per_week: Option<Vec<ConstraintTeacherMaxRealDaysPerWeek>>,
    #[serde(rename = "ConstraintTeacherMaxTwoActivityTagsPerDayFromN1N2N3")]
    pub constraint_teacher_max_two_activity_tags_per_day_from_n1_n2_n3: Option<ConstraintTeacherMaxTwoActivityTagsPerDayFromN1N2N3>,
    #[serde(rename = "ConstraintStudentsMaxHoursDaily")]
    pub constraint_students_max_hours_daily: Option<Vec<ConstraintStudentsMaxHoursDaily>>,
    #[serde(rename = "ConstraintTeacherActivityTagMaxHoursDaily")]
    pub constraint_teacher_activity_tag_max_hours_daily: Option<Vec<ConstraintTeacherActivityTagMaxHoursDaily>>,
    #[serde(rename = "ConstraintTeachersMaxHoursDaily")]
    pub constraint_teachers_max_hours_daily: Option<Vec<ConstraintTeachersMaxHoursDaily>>,
    #[serde(rename = "ConstraintMinGapsBetweenActivities")]
    pub constraint_min_gaps_between_activities: Option<Vec<ConstraintMinGapsBetweenActivities>>,
    #[serde(rename = "ConstraintStudentsActivityTagMaxHoursContinuously")]
    pub constraint_students_activity_tag_max_hours_continuously: Option<Vec<ConstraintStudentsActivityTagMaxHoursContinuously>>,
    #[serde(rename = "ConstraintActivityPreferredTimeSlots")]
    pub constraint_activity_preferred_time_slots: Option<Vec<ConstraintActivityPreferredTimeSlots>>,
    #[serde(rename = "ConstraintTwoActivitiesOrdered")]
    pub constraint_two_activities_ordered: Option<Vec<ConstraintTwoActivitiesOrdered>>,
    #[serde(rename = "ConstraintTwoActivitiesGrouped")]
    pub constraint_two_activities_grouped: Option<Vec<ConstraintTwoActivitiesGrouped>>,
    #[serde(rename = "ConstraintTwoActivitiesConsecutive")]
    pub constraint_two_activities_consecutive: Option<Vec<ConstraintTwoActivitiesConsecutive>>,
    #[serde(rename = "ConstraintTeachersMaxMorningsPerWeek")]
    pub constraint_teachers_max_mornings_per_week: Option<ConstraintTeachersMaxMorningsPerWeek>,
    #[serde(rename = "ConstraintTeachersActivityTagMaxHoursDaily")]
    pub constraint_teachers_activity_tag_max_hours_daily: Option<Vec<ConstraintTeachersActivityTagMaxHoursDaily>>,
    #[serde(rename = "ConstraintStudentsActivityTagMaxHoursDaily")]
    pub constraint_students_activity_tag_max_hours_daily: Option<Vec<ConstraintStudentsActivityTagMaxHoursDaily>>,
    #[serde(rename = "ConstraintTeacherMinHoursDailyRealDays")]
    pub constraint_teacher_min_hours_daily_real_days: Option<Vec<ConstraintTeacherMinHoursDailyRealDays>>,
    #[serde(rename = "ConstraintTeacherMaxHoursDailyHalfDays")]
    pub constraint_teacher_max_hours_daily_half_days: Option<Vec<ConstraintTeacherMaxHoursDailyHalfDays>>,
    #[serde(rename = "ConstraintTeacherMinDaysPerWeek")]
    pub constraint_teacher_min_days_per_week: Option<Vec<ConstraintTeacherMinDaysPerWeek>>,
    #[serde(rename = "ConstraintTeacherIntervalMaxDaysPerWeek")]
    pub constraint_teacher_interval_max_days_per_week: Option<Vec<ConstraintTeacherIntervalMaxDaysPerWeek>>,
    #[serde(rename = "ConstraintTeachersMinDaysPerWeek")]
    pub constraint_teachers_min_days_per_week: Option<ConstraintTeachersMinDaysPerWeek>,
    #[serde(rename = "ConstraintTeachersMaxTwoActivityTagsPerDayFromN1N2N3")]
    pub constraint_teachers_max_two_activity_tags_per_day_from_n1_n2_n3: Option<ConstraintTeachersMaxTwoActivityTagsPerDayFromN1N2N3>,
    #[serde(rename = "ConstraintTeachersIntervalMaxDaysPerWeek")]
    pub constraint_teachers_interval_max_days_per_week: Option<ConstraintTeachersIntervalMaxDaysPerWeek>,
    #[serde(rename = "ConstraintThreeActivitiesGrouped")]
    pub constraint_three_activities_grouped: Option<Vec<ConstraintThreeActivitiesGrouped>>,
    #[serde(rename = "ConstraintStudentsIntervalMaxDaysPerWeek")]
    pub constraint_students_interval_max_days_per_week: Option<ConstraintStudentsIntervalMaxDaysPerWeek>,
    #[serde(rename = "ConstraintStudentsMinRestingHours")]
    pub constraint_students_min_resting_hours: Option<Vec<ConstraintStudentsMinRestingHours>>,
    #[serde(rename = "ConstraintTeachersMaxSpanPerDay")]
    pub constraint_teachers_max_span_per_day: Option<ConstraintTeachersMaxSpanPerDay>,
    #[serde(rename = "ConstraintTeachersMinRestingHours")]
    pub constraint_teachers_min_resting_hours: Option<Vec<ConstraintTeachersMinRestingHours>>,
    #[serde(rename = "ConstraintTeacherMinRestingHours")]
    pub constraint_teacher_min_resting_hours: Option<Vec<ConstraintTeacherMinRestingHours>>,
    #[serde(rename = "ConstraintTeachersMaxDaysPerWeek")]
    pub constraint_teachers_max_days_per_week: Option<ConstraintTeachersMaxDaysPerWeek>,
    #[serde(rename = "ConstraintStudentsMaxHoursContinuously")]
    pub constraint_students_max_hours_continuously: Option<ConstraintStudentsMaxHoursContinuously>,
    #[serde(rename = "ConstraintTeacherMaxSpanPerDay")]
    pub constraint_teacher_max_span_per_day: Option<Vec<ConstraintTeacherMaxSpanPerDay>>,
    #[serde(rename = "ConstraintStudentsSetActivityTagMaxHoursDaily")]
    pub constraint_students_set_activity_tag_max_hours_daily: Option<Vec<ConstraintStudentsSetActivityTagMaxHoursDaily>>,
    #[serde(rename = "ConstraintStudentsMinGapsBetweenOrderedPairOfActivityTags")]
    pub constraint_students_min_gaps_between_ordered_pair_of_activity_tags: Option<Vec<ConstraintStudentsMinGapsBetweenOrderedPairOfActivityTags>>,
    #[serde(rename = "ConstraintTeachersActivityTagMaxHoursContinuously")]
    pub constraint_teachers_activity_tag_max_hours_continuously: Option<Vec<ConstraintTeachersActivityTagMaxHoursContinuously>>,
    #[serde(rename = "ConstraintStudentsSetMinRestingHours")]
    pub constraint_students_set_min_resting_hours: Option<Vec<ConstraintStudentsSetMinRestingHours>>,
    #[serde(rename = "ConstraintTeachersMinGapsBetweenOrderedPairOfActivityTags")]
    pub constraint_teachers_min_gaps_between_ordered_pair_of_activity_tags: Option<ConstraintTeachersMinGapsBetweenOrderedPairOfActivityTags>,
    #[serde(rename = "ConstraintTeachersMaxSingleGapsInSelectedTimeSlots")]
    pub constraint_teachers_max_single_gaps_in_selected_time_slots: Option<Vec<ConstraintTeachersMaxSingleGapsInSelectedTimeSlots>>,
    #[serde(rename = "ConstraintStudentsSetActivityTagMaxHoursContinuously")]
    pub constraint_students_set_activity_tag_max_hours_continuously: Option<Vec<ConstraintStudentsSetActivityTagMaxHoursContinuously>>,
    #[serde(rename = "ConstraintTeachersMinGapsBetweenActivityTag")]
    pub constraint_teachers_min_gaps_between_activity_tag: Option<ConstraintTeachersMinGapsBetweenActivityTag>,
    #[serde(rename = "ConstraintTeacherMinGapsBetweenOrderedPairOfActivityTags")]
    pub constraint_teacher_min_gaps_between_ordered_pair_of_activity_tags: Option<Vec<ConstraintTeacherMinGapsBetweenOrderedPairOfActivityTags>>,
    #[serde(rename = "ConstraintTeachersMaxGapsPerWeekForRealDays")]
    pub constraint_teachers_max_gaps_per_week_for_real_days: Option<ConstraintTeachersMaxGapsPerWeekForRealDays>,
    #[serde(rename = "ConstraintTeachersAfternoonsEarlyMaxBeginningsAtSecondHour")]
    pub constraint_teachers_afternoons_early_max_beginnings_at_second_hour: Option<ConstraintTeachersAfternoonsEarlyMaxBeginningsAtSecondHour>,
    #[serde(rename = "ConstraintTeachersMinHoursDailyRealDays")]
    pub constraint_teachers_min_hours_daily_real_days: Option<ConstraintTeachersMinHoursDailyRealDays>,
    #[serde(rename = "ConstraintTeachersMinAfternoonsPerWeek")]
    pub constraint_teachers_min_afternoons_per_week: Option<ConstraintTeachersMinAfternoonsPerWeek>,
    #[serde(rename = "ConstraintTeachersOccupyMaxSetsOfTimeSlotsFromSelection")]
    pub constraint_teachers_occupy_max_sets_of_time_slots_from_selection: Option<Vec<ConstraintTeachersOccupyMaxSetsOfTimeSlotsFromSelection>>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintBasicCompulsoryTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesNotOverlapping {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesSameStartingDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivitiesSameStartingDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesSameStartingDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesPreferredStartingTimes {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
    #[serde(rename = "Students_Name")]
    pub students_name: Option<String>,
    #[serde(rename = "Subject_Name")]
    pub subject_name: Option<String>,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: Option<String>,
    #[serde(rename = "Duration")]
    pub duration: String,
    #[serde(rename = "Number_of_Preferred_Starting_Times")]
    pub number_of_preferred_starting_times: String,
    #[serde(rename = "Preferred_Starting_Time")]
    pub preferred_starting_time: Vec<ConstraintActivitiesPreferredStartingTimesPreferredStartingTime>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
    #[serde(rename = "Students")]
    pub students: Option<String>,
    #[serde(rename = "Subject")]
    pub subject: Option<String>,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesPreferredStartingTimesPreferredStartingTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Preferred_Starting_Day")]
    pub preferred_starting_day: Option<String>,
    #[serde(rename = "Preferred_Starting_Hour")]
    pub preferred_starting_hour: Option<String>,
    #[serde(rename = "Day")]
    pub day: Option<String>,
    #[serde(rename = "Hour")]
    pub hour: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityTagsNotOverlapping {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activity_Tags")]
    pub number_of_activity_tags: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesMaxSimultaneousInSelectedTimeSlots {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Number_of_Selected_Time_Slots")]
    pub number_of_selected_time_slots: String,
    #[serde(rename = "Selected_Time_Slot")]
    pub selected_time_slot: Vec<ConstraintActivitiesMaxSimultaneousInSelectedTimeSlotsSelectedTimeSlot>,
    #[serde(rename = "Max_Number_of_Simultaneous_Activities")]
    pub max_number_of_simultaneous_activities: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesMaxSimultaneousInSelectedTimeSlotsSelectedTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Selected_Day")]
    pub selected_day: Option<String>,
    #[serde(rename = "Selected_Hour")]
    pub selected_hour: Option<String>,
    #[serde(rename = "Day")]
    pub day: Option<String>,
    #[serde(rename = "Hour")]
    pub hour: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesOccupyMaxTimeSlotsFromSelection {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Number_of_Selected_Time_Slots")]
    pub number_of_selected_time_slots: String,
    #[serde(rename = "Selected_Time_Slot")]
    pub selected_time_slot: Vec<ConstraintActivitiesOccupyMaxTimeSlotsFromSelectionSelectedTimeSlot>,
    #[serde(rename = "Max_Number_of_Occupied_Time_Slots")]
    pub max_number_of_occupied_time_slots: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesOccupyMaxTimeSlotsFromSelectionSelectedTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Selected_Day")]
    pub selected_day: Option<String>,
    #[serde(rename = "Selected_Hour")]
    pub selected_hour: Option<String>,
    #[serde(rename = "Day")]
    pub day: Option<String>,
    #[serde(rename = "Hour")]
    pub hour: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintBreakTimes {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Break_Times")]
    pub number_of_break_times: String,
    #[serde(rename = "Break_Time")]
    pub break_time: Option<Vec<BreakTime>>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct BreakTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Day")]
    pub day: String,
    #[serde(rename = "Hour")]
    pub hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesMinSimultaneousInSelectedTimeSlots {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Number_of_Selected_Time_Slots")]
    pub number_of_selected_time_slots: String,
    #[serde(rename = "Selected_Time_Slot")]
    pub selected_time_slot: Vec<ConstraintActivitiesMinSimultaneousInSelectedTimeSlotsSelectedTimeSlot>,
    #[serde(rename = "Min_Number_of_Simultaneous_Activities")]
    pub min_number_of_simultaneous_activities: String,
    #[serde(rename = "Allow_Empty_Slots")]
    pub allow_empty_slots: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesMinSimultaneousInSelectedTimeSlotsSelectedTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Selected_Day")]
    pub selected_day: Option<String>,
    #[serde(rename = "Selected_Hour")]
    pub selected_hour: Option<String>,
    #[serde(rename = "Day")]
    pub day: Option<String>,
    #[serde(rename = "Hour")]
    pub hour: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintMaxTotalActivitiesFromSetInSelectedTimeSlots {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Number_of_Selected_Time_Slots")]
    pub number_of_selected_time_slots: String,
    #[serde(rename = "Selected_Time_Slot")]
    pub selected_time_slot: Vec<ConstraintMaxTotalActivitiesFromSetInSelectedTimeSlotsSelectedTimeSlot>,
    #[serde(rename = "Max_Total_Number_of_Activities")]
    pub max_total_number_of_activities: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintMaxTotalActivitiesFromSetInSelectedTimeSlotsSelectedTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Selected_Day")]
    pub selected_day: String,
    #[serde(rename = "Selected_Hour")]
    pub selected_hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredStartingTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: String,
    #[serde(rename = "Preferred_Day")]
    pub preferred_day: Option<String>,
    #[serde(rename = "Preferred_Hour")]
    pub preferred_hour: Option<String>,
    #[serde(rename = "Permanently_Locked")]
    pub permanently_locked: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
    #[serde(rename = "Day")]
    pub day: Option<String>,
    #[serde(rename = "Hour")]
    pub hour: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredStartingTimes {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: String,
    #[serde(rename = "Number_of_Preferred_Starting_Times")]
    pub number_of_preferred_starting_times: String,
    #[serde(rename = "Preferred_Starting_Time")]
    pub preferred_starting_time: Vec<ConstraintActivityPreferredStartingTimesPreferredStartingTime>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredStartingTimesPreferredStartingTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Day")]
    pub day: Option<String>,
    #[serde(rename = "Hour")]
    pub hour: Option<String>,
    #[serde(rename = "Preferred_Starting_Day")]
    pub preferred_starting_day: Option<String>,
    #[serde(rename = "Preferred_Starting_Hour")]
    pub preferred_starting_hour: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherNotAvailableTimes {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Number_of_Not_Available_Times")]
    pub number_of_not_available_times: String,
    #[serde(rename = "Not_Available_Time")]
    pub not_available_time: Option<Vec<ConstraintTeacherNotAvailableTimesNotAvailableTime>>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherNotAvailableTimesNotAvailableTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Day")]
    pub day: String,
    #[serde(rename = "Hour")]
    pub hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
    #[serde(rename = "Minimum_Hours_Daily")]
    pub minimum_hours_daily: String,
    #[serde(rename = "Allow_Empty_Days")]
    pub allow_empty_days: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetNotAvailableTimes {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Number_of_Not_Available_Times")]
    pub number_of_not_available_times: String,
    #[serde(rename = "Not_Available_Time")]
    pub not_available_time: Option<Vec<ConstraintStudentsSetNotAvailableTimesNotAvailableTime>>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetNotAvailableTimesNotAvailableTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Day")]
    pub day: String,
    #[serde(rename = "Hour")]
    pub hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMinHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Hours_Daily")]
    pub minimum_hours_daily: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Allow_Empty_Days")]
    pub allow_empty_days: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxGapsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTwoActivitiesOrderedIfSameDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "First_Activity_Id")]
    pub first_activity_id: String,
    #[serde(rename = "Second_Activity_Id")]
    pub second_activity_id: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintMinDaysBetweenActivities {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Consecutive_If_Same_Day")]
    pub consecutive_if_same_day: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "MinDays")]
    pub min_days: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesSameStartingTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMinGapsBetweenOrderedPairOfActivityTags {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "First_Activity_Tag")]
    pub first_activity_tag: String,
    #[serde(rename = "Second_Activity_Tag")]
    pub second_activity_tag: String,
    #[serde(rename = "MinGaps")]
    pub min_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxGapsPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxGapsPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetIntervalMaxDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Interval_Start_Hour")]
    pub interval_start_hour: String,
    #[serde(rename = "Interval_End_Hour")]
    pub interval_end_hour: String,
    #[serde(rename = "Max_Days_Per_Week")]
    pub max_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetEarlyMaxBeginningsAtSecondHour {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Beginnings_At_Second_Hour")]
    pub max_beginnings_at_second_hour: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxHoursDailyInInterval {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Interval_Start_Hour")]
    pub interval_start_hour: String,
    #[serde(rename = "Interval_End_Hour")]
    pub interval_end_hour: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxGapsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxHoursDailyInInterval {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Interval_Start_Hour")]
    pub interval_start_hour: String,
    #[serde(rename = "Interval_End_Hour")]
    pub interval_end_hour: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxHoursContinuously {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Continuously")]
    pub maximum_hours_continuously: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintMaxDaysBetweenActivities {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "MaxDays")]
    pub max_days: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesSameStartingHour {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxGapsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxGapsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Hours_Daily")]
    pub minimum_hours_daily: String,
    #[serde(rename = "Allow_Empty_Days")]
    pub allow_empty_days: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Hours_Daily")]
    pub minimum_hours_daily: String,
    #[serde(rename = "Allow_Empty_Days")]
    pub allow_empty_days: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsEarlyMaxBeginningsAtSecondHour {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Beginnings_At_Second_Hour")]
    pub max_beginnings_at_second_hour: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxHoursDailyRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxAfternoonsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Afternoons_Per_Week")]
    pub max_afternoons_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinHoursPerMorning {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Hours_Per_Morning")]
    pub minimum_hours_per_morning: String,
    #[serde(rename = "Allow_Empty_Mornings")]
    pub allow_empty_mornings: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxZeroGapsPerAfternoon {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityEndsStudentsDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxHoursDailyRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherActivityTagMaxHoursDailyRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesMaxInAterm {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Max_Number_of_Activities_in_A_Term")]
    pub max_number_of_activities_in_a_term: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivitiesMaxInAtermComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesMaxInAtermComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesOccupyMaxTerms {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Max_Number_of_Occupied_Terms")]
    pub max_number_of_occupied_terms: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivitiesOccupyMaxTermsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesOccupyMaxTermsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesPreferredTimeSlots {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
    #[serde(rename = "Students_Name")]
    pub students_name: Option<String>,
    #[serde(rename = "Subject_Name")]
    pub subject_name: Option<String>,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: Option<String>,
    #[serde(rename = "Duration")]
    pub duration: String,
    #[serde(rename = "Number_of_Preferred_Time_Slots")]
    pub number_of_preferred_time_slots: String,
    #[serde(rename = "Preferred_Time_Slot")]
    pub preferred_time_slot: Vec<ConstraintActivitiesPreferredTimeSlotsPreferredTimeSlot>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivitiesPreferredTimeSlotsComments,
    #[serde(rename = "Teacher")]
    pub teacher: Option<ConstraintActivitiesPreferredTimeSlotsTeacher>,
    #[serde(rename = "Students")]
    pub students: Option<String>,
    #[serde(rename = "Subject")]
    pub subject: Option<String>,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesPreferredTimeSlotsPreferredTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Preferred_Day")]
    pub preferred_day: Option<String>,
    #[serde(rename = "Preferred_Hour")]
    pub preferred_hour: Option<String>,
    #[serde(rename = "Day")]
    pub day: Option<String>,
    #[serde(rename = "Hour")]
    pub hour: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesPreferredTimeSlotsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesPreferredTimeSlotsTeacher {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubactivitiesPreferredStartingTimes {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Component_Number")]
    pub component_number: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Students_Name")]
    pub students_name: String,
    #[serde(rename = "Subject_Name")]
    pub subject_name: String,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: String,
    #[serde(rename = "Duration")]
    pub duration: Option<ConstraintSubactivitiesPreferredStartingTimesDuration>,
    #[serde(rename = "Number_of_Preferred_Starting_Times")]
    pub number_of_preferred_starting_times: String,
    #[serde(rename = "Preferred_Starting_Time")]
    pub preferred_starting_time: Vec<ConstraintSubactivitiesPreferredStartingTimesPreferredStartingTime>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintSubactivitiesPreferredStartingTimesComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubactivitiesPreferredStartingTimesDuration {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubactivitiesPreferredStartingTimesPreferredStartingTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Preferred_Starting_Day")]
    pub preferred_starting_day: String,
    #[serde(rename = "Preferred_Starting_Hour")]
    pub preferred_starting_hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubactivitiesPreferredStartingTimesComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubactivitiesPreferredTimeSlots {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Component_Number")]
    pub component_number: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Students_Name")]
    pub students_name: ConstraintSubactivitiesPreferredTimeSlotsStudentsName,
    #[serde(rename = "Subject_Name")]
    pub subject_name: String,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: String,
    #[serde(rename = "Duration")]
    pub duration: ConstraintSubactivitiesPreferredTimeSlotsDuration,
    #[serde(rename = "Number_of_Preferred_Time_Slots")]
    pub number_of_preferred_time_slots: String,
    #[serde(rename = "Preferred_Time_Slot")]
    pub preferred_time_slot: Vec<ConstraintSubactivitiesPreferredTimeSlotsPreferredTimeSlot>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintSubactivitiesPreferredTimeSlotsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubactivitiesPreferredTimeSlotsStudentsName {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubactivitiesPreferredTimeSlotsDuration {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubactivitiesPreferredTimeSlotsPreferredTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Preferred_Day")]
    pub preferred_day: String,
    #[serde(rename = "Preferred_Hour")]
    pub preferred_hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubactivitiesPreferredTimeSlotsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxGapsPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxGapsPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxGapsPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxSpanPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Span")]
    pub max_span: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxSpanPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxSpanPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxThreeConsecutiveDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Allow_Afternoon_Morning_Afternoon_Morning_Exception")]
    pub allow_afternoon_morning_afternoon_morning_exception: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxThreeConsecutiveDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxThreeConsecutiveDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetActivityTagMaxHoursDailyRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsSetActivityTagMaxHoursDailyRealDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetActivityTagMaxHoursDailyRealDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersActivityTagMaxHoursDailyRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersActivityTagMaxHoursDailyRealDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersActivityTagMaxHoursDailyRealDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxHoursDailyRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxHoursDailyRealDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxHoursDailyRealDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinRestingHoursBetweenMorningAndAfternoon {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Resting_Hours")]
    pub minimum_resting_hours: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMinRestingHoursBetweenMorningAndAfternoonComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinRestingHoursBetweenMorningAndAfternoonComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsAfternoonsEarlyMaxBeginningsAtSecondHour {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Beginnings_At_Second_Hour")]
    pub max_beginnings_at_second_hour: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsAfternoonsEarlyMaxBeginningsAtSecondHourComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsAfternoonsEarlyMaxBeginningsAtSecondHourComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxHoursContinuously {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Maximum_Hours_Continuously")]
    pub maximum_hours_continuously: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxHoursContinuouslyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxHoursContinuouslyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsActivityTagMaxHoursDailyRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsActivityTagMaxHoursDailyRealDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsActivityTagMaxHoursDailyRealDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxGapsPerRealDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Allow_One_Day_Exception_of_Plus_One")]
    pub allow_one_day_exception_of_plus_one: Option<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxGapsPerRealDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxGapsPerRealDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
    #[serde(rename = "Max_Days_Per_Week")]
    pub max_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxDaysPerWeekComments,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: String,
    #[serde(rename = "Preferred_Day")]
    pub preferred_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivityPreferredDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesOccupyMinTimeSlotsFromSelection {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Number_of_Selected_Time_Slots")]
    pub number_of_selected_time_slots: String,
    #[serde(rename = "Selected_Time_Slot")]
    pub selected_time_slot: Vec<ConstraintActivitiesOccupyMinTimeSlotsFromSelectionSelectedTimeSlot>,
    #[serde(rename = "Min_Number_of_Occupied_Time_Slots")]
    pub min_number_of_occupied_time_slots: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivitiesOccupyMinTimeSlotsFromSelectionComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesOccupyMinTimeSlotsFromSelectionSelectedTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Selected_Day")]
    pub selected_day: Option<String>,
    #[serde(rename = "Selected_Hour")]
    pub selected_hour: Option<String>,
    #[serde(rename = "Day")]
    pub day: Option<String>,
    #[serde(rename = "Hour")]
    pub hour: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesOccupyMinTimeSlotsFromSelectionComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxSpanPerRealDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Max_Span")]
    pub max_span: String,
    #[serde(rename = "Allow_One_Day_Exception_of_Plus_One")]
    pub allow_one_day_exception_of_plus_one: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxSpanPerRealDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxSpanPerRealDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherAfternoonsEarlyMaxBeginningsAtSecondHour {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Beginnings_At_Second_Hour")]
    pub max_beginnings_at_second_hour: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherAfternoonsEarlyMaxBeginningsAtSecondHourComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherAfternoonsEarlyMaxBeginningsAtSecondHourComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxMorningsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Mornings_Per_Week")]
    pub max_mornings_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxMorningsPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxMorningsPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Days_Per_Week")]
    pub max_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxDaysPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxAfternoonsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Afternoons_Per_Week")]
    pub max_afternoons_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxAfternoonsPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxAfternoonsPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinRestingHoursBetweenMorningAndAfternoon {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Resting_Hours")]
    pub minimum_resting_hours: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMinRestingHoursBetweenMorningAndAfternoonComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinRestingHoursBetweenMorningAndAfternoonComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinRealDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Minimum_Days_Per_Week")]
    pub minimum_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMinRealDaysPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinRealDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesEndStudentsDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Students_Name")]
    pub students_name: String,
    #[serde(rename = "Subject_Name")]
    pub subject_name: String,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: ConstraintActivitiesEndStudentsDayActivityTagName,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivitiesEndStudentsDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesEndStudentsDayActivityTagName {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesEndStudentsDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxThreeConsecutiveDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Allow_Afternoon_Morning_Afternoon_Morning_Exception")]
    pub allow_afternoon_morning_afternoon_morning_exception: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxThreeConsecutiveDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxThreeConsecutiveDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxAfternoonsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
    #[serde(rename = "Max_Afternoons_Per_Week")]
    pub max_afternoons_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxAfternoonsPerWeekComments,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxAfternoonsPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherActivityTagMinHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Minimum_Hours_Daily")]
    pub minimum_hours_daily: String,
    #[serde(rename = "Minimum_Days_With_Tag")]
    pub minimum_days_with_tag: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherActivityTagMinHoursDailyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherActivityTagMinHoursDailyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsActivityTagMinHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Minimum_Hours_Daily")]
    pub minimum_hours_daily: String,
    #[serde(rename = "Minimum_Days_With_Tag")]
    pub minimum_days_with_tag: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsActivityTagMinHoursDailyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsActivityTagMinHoursDailyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxGapsPerRealDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Allow_One_Day_Exception_of_Plus_One")]
    pub allow_one_day_exception_of_plus_one: Option<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxGapsPerRealDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxGapsPerRealDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxZeroGapsPerAfternoon {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxZeroGapsPerAfternoonComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxZeroGapsPerAfternoonComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxMorningsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Max_Mornings_Per_Week")]
    pub max_mornings_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsSetMaxMorningsPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxMorningsPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxAfternoonsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Max_Afternoons_Per_Week")]
    pub max_afternoons_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsSetMaxAfternoonsPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxAfternoonsPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxMorningsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Max_Mornings_Per_Week")]
    pub max_mornings_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxMorningsPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxMorningsPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxGapsPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxGapsPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxGapsPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxRealDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
    #[serde(rename = "Max_Days_Per_Week")]
    pub max_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxRealDaysPerWeekComments,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxRealDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxTwoActivityTagsPerDayFromN1N2N3 {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxTwoActivityTagsPerDayFromN1N2N3Comments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxTwoActivityTagsPerDayFromN1N2N3Comments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxHoursDailyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxHoursDailyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherActivityTagMaxHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: Option<String>,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherActivityTagMaxHoursDailyComments,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherActivityTagMaxHoursDailyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxHoursDailyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxHoursDailyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintMinGapsBetweenActivities {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "MinGaps")]
    pub min_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintMinGapsBetweenActivitiesComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintMinGapsBetweenActivitiesComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsActivityTagMaxHoursContinuously {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Maximum_Hours_Continuously")]
    pub maximum_hours_continuously: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsActivityTagMaxHoursContinuouslyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsActivityTagMaxHoursContinuouslyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredTimeSlots {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: String,
    #[serde(rename = "Number_of_Preferred_Time_Slots")]
    pub number_of_preferred_time_slots: String,
    #[serde(rename = "Preferred_Time_Slot")]
    pub preferred_time_slot: Vec<ConstraintActivityPreferredTimeSlotsPreferredTimeSlot>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivityPreferredTimeSlotsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredTimeSlotsPreferredTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Preferred_Day")]
    pub preferred_day: String,
    #[serde(rename = "Preferred_Hour")]
    pub preferred_hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredTimeSlotsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTwoActivitiesOrdered {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "First_Activity_Id")]
    pub first_activity_id: String,
    #[serde(rename = "Second_Activity_Id")]
    pub second_activity_id: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTwoActivitiesOrderedComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTwoActivitiesOrderedComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTwoActivitiesGrouped {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "First_Activity_Id")]
    pub first_activity_id: String,
    #[serde(rename = "Second_Activity_Id")]
    pub second_activity_id: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTwoActivitiesGroupedComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTwoActivitiesGroupedComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTwoActivitiesConsecutive {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "First_Activity_Id")]
    pub first_activity_id: String,
    #[serde(rename = "Second_Activity_Id")]
    pub second_activity_id: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTwoActivitiesConsecutiveComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTwoActivitiesConsecutiveComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxMorningsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Mornings_Per_Week")]
    pub max_mornings_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxMorningsPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxMorningsPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersActivityTagMaxHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: Option<String>,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersActivityTagMaxHoursDailyComments,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersActivityTagMaxHoursDailyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsActivityTagMaxHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsActivityTagMaxHoursDailyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsActivityTagMaxHoursDailyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinHoursDailyRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Minimum_Hours_Daily")]
    pub minimum_hours_daily: String,
    #[serde(rename = "Allow_Empty_Days")]
    pub allow_empty_days: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMinHoursDailyRealDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinHoursDailyRealDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxHoursDailyHalfDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxHoursDailyHalfDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxHoursDailyHalfDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Minimum_Days_Per_Week")]
    pub minimum_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMinDaysPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherIntervalMaxDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
    #[serde(rename = "Interval_Start_Hour")]
    pub interval_start_hour: String,
    #[serde(rename = "Interval_End_Hour")]
    pub interval_end_hour: String,
    #[serde(rename = "Max_Days_Per_Week")]
    pub max_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherIntervalMaxDaysPerWeekComments,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherIntervalMaxDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Days_Per_Week")]
    pub minimum_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMinDaysPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxTwoActivityTagsPerDayFromN1N2N3 {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxTwoActivityTagsPerDayFromN1N2N3Comments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxTwoActivityTagsPerDayFromN1N2N3Comments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersIntervalMaxDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Interval_Start_Hour")]
    pub interval_start_hour: String,
    #[serde(rename = "Interval_End_Hour")]
    pub interval_end_hour: String,
    #[serde(rename = "Max_Days_Per_Week")]
    pub max_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersIntervalMaxDaysPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersIntervalMaxDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintThreeActivitiesGrouped {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "First_Activity_Id")]
    pub first_activity_id: String,
    #[serde(rename = "Second_Activity_Id")]
    pub second_activity_id: String,
    #[serde(rename = "Third_Activity_Id")]
    pub third_activity_id: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintThreeActivitiesGroupedComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintThreeActivitiesGroupedComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsIntervalMaxDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Interval_Start_Hour")]
    pub interval_start_hour: String,
    #[serde(rename = "Interval_End_Hour")]
    pub interval_end_hour: String,
    #[serde(rename = "Max_Days_Per_Week")]
    pub max_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsIntervalMaxDaysPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsIntervalMaxDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinRestingHours {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Resting_Hours")]
    pub minimum_resting_hours: String,
    #[serde(rename = "Circular")]
    pub circular: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMinRestingHoursComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinRestingHoursComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxSpanPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Span")]
    pub max_span: String,
    #[serde(rename = "Allow_One_Day_Exception_of_Plus_One")]
    pub allow_one_day_exception_of_plus_one: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxSpanPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxSpanPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinRestingHours {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Resting_Hours")]
    pub minimum_resting_hours: String,
    #[serde(rename = "Circular")]
    pub circular: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMinRestingHoursComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinRestingHoursComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinRestingHours {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: String,
    #[serde(rename = "Minimum_Resting_Hours")]
    pub minimum_resting_hours: String,
    #[serde(rename = "Circular")]
    pub circular: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMinRestingHoursComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinRestingHoursComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxDaysPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Days_Per_Week")]
    pub max_days_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxDaysPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxDaysPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxHoursContinuously {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Continuously")]
    pub maximum_hours_continuously: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxHoursContinuouslyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxHoursContinuouslyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxSpanPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher_Name")]
    pub teacher_name: Option<String>,
    #[serde(rename = "Max_Span")]
    pub max_span: String,
    #[serde(rename = "Allow_One_Day_Exception_of_Plus_One")]
    pub allow_one_day_exception_of_plus_one: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxSpanPerDayComments,
    #[serde(rename = "Teacher")]
    pub teacher: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxSpanPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetActivityTagMaxHoursDaily {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Daily")]
    pub maximum_hours_daily: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsSetActivityTagMaxHoursDailyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetActivityTagMaxHoursDailyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinGapsBetweenOrderedPairOfActivityTags {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "First_Activity_Tag")]
    pub first_activity_tag: String,
    #[serde(rename = "Second_Activity_Tag")]
    pub second_activity_tag: String,
    #[serde(rename = "MinGaps")]
    pub min_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMinGapsBetweenOrderedPairOfActivityTagsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinGapsBetweenOrderedPairOfActivityTagsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersActivityTagMaxHoursContinuously {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag_Name")]
    pub activity_tag_name: Option<String>,
    #[serde(rename = "Maximum_Hours_Continuously")]
    pub maximum_hours_continuously: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersActivityTagMaxHoursContinuouslyComments,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersActivityTagMaxHoursContinuouslyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMinRestingHours {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Resting_Hours")]
    pub minimum_resting_hours: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Circular")]
    pub circular: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsSetMinRestingHoursComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMinRestingHoursComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinGapsBetweenOrderedPairOfActivityTags {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "First_Activity_Tag")]
    pub first_activity_tag: String,
    #[serde(rename = "Second_Activity_Tag")]
    pub second_activity_tag: String,
    #[serde(rename = "MinGaps")]
    pub min_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMinGapsBetweenOrderedPairOfActivityTagsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinGapsBetweenOrderedPairOfActivityTagsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxSingleGapsInSelectedTimeSlots {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Single_Gaps")]
    pub max_single_gaps: String,
    #[serde(rename = "Number_of_Selected_Time_Slots")]
    pub number_of_selected_time_slots: String,
    #[serde(rename = "Selected_Time_Slot")]
    pub selected_time_slot: Vec<ConstraintTeachersMaxSingleGapsInSelectedTimeSlotsSelectedTimeSlot>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxSingleGapsInSelectedTimeSlotsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxSingleGapsInSelectedTimeSlotsSelectedTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Day")]
    pub day: String,
    #[serde(rename = "Hour")]
    pub hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxSingleGapsInSelectedTimeSlotsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetActivityTagMaxHoursContinuously {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Hours_Continuously")]
    pub maximum_hours_continuously: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsSetActivityTagMaxHoursContinuouslyComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetActivityTagMaxHoursContinuouslyComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinGapsBetweenActivityTag {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "MinGaps")]
    pub min_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMinGapsBetweenActivityTagComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinGapsBetweenActivityTagComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinGapsBetweenOrderedPairOfActivityTags {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "First_Activity_Tag")]
    pub first_activity_tag: String,
    #[serde(rename = "Second_Activity_Tag")]
    pub second_activity_tag: String,
    #[serde(rename = "MinGaps")]
    pub min_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMinGapsBetweenOrderedPairOfActivityTagsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinGapsBetweenOrderedPairOfActivityTagsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxGapsPerWeekForRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Gaps")]
    pub max_gaps: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxGapsPerWeekForRealDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxGapsPerWeekForRealDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersAfternoonsEarlyMaxBeginningsAtSecondHour {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Beginnings_At_Second_Hour")]
    pub max_beginnings_at_second_hour: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersAfternoonsEarlyMaxBeginningsAtSecondHourComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersAfternoonsEarlyMaxBeginningsAtSecondHourComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinHoursDailyRealDays {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Hours_Daily")]
    pub minimum_hours_daily: String,
    #[serde(rename = "Allow_Empty_Days")]
    pub allow_empty_days: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMinHoursDailyRealDaysComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinHoursDailyRealDaysComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinAfternoonsPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Minimum_Afternoons_Per_Week")]
    pub minimum_afternoons_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMinAfternoonsPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinAfternoonsPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersOccupyMaxSetsOfTimeSlotsFromSelection {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Maximum_Number_of_Occupied_Sets")]
    pub maximum_number_of_occupied_sets: String,
    #[serde(rename = "Number_of_Selected_Sets_of_Time_Slots")]
    pub number_of_selected_sets_of_time_slots: String,
    #[serde(rename = "Selected_Set_of_Time_Slots")]
    pub selected_set_of_time_slots: Vec<SelectedSetOfTimeSlots>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersOccupyMaxSetsOfTimeSlotsFromSelectionComments,
}

#[derive(Serialize, Deserialize)]
pub struct SelectedSetOfTimeSlots {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Number_of_Selected_Time_Slots")]
    pub number_of_selected_time_slots: String,
    #[serde(rename = "Selected_Time_Slot")]
    pub selected_time_slot: Vec<SelectedSetOfTimeSlotsSelectedTimeSlot>,
}

#[derive(Serialize, Deserialize)]
pub struct SelectedSetOfTimeSlotsSelectedTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Day")]
    pub day: String,
    #[serde(rename = "Hour")]
    pub hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersOccupyMaxSetsOfTimeSlotsFromSelectionComments {
}

#[derive(Serialize, Deserialize)]
pub struct SpaceConstraintsList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "ConstraintBasicCompulsorySpace")]
    pub constraint_basic_compulsory_space: ConstraintBasicCompulsorySpace,
    #[serde(rename = "ConstraintActivityPreferredRoom")]
    pub constraint_activity_preferred_room: Option<Vec<ConstraintActivityPreferredRoom>>,
    #[serde(rename = "ConstraintActivityPreferredRooms")]
    pub constraint_activity_preferred_rooms: Option<Vec<ConstraintActivityPreferredRooms>>,
    #[serde(rename = "ConstraintTeacherHomeRoom")]
    pub constraint_teacher_home_room: Option<Vec<ConstraintTeacherHomeRoom>>,
    #[serde(rename = "ConstraintStudentsSetHomeRoom")]
    pub constraint_students_set_home_room: Option<Vec<ConstraintStudentsSetHomeRoom>>,
    #[serde(rename = "ConstraintSubjectPreferredRoom")]
    pub constraint_subject_preferred_room: Option<Vec<ConstraintSubjectPreferredRoom>>,
    #[serde(rename = "ConstraintSubjectPreferredRooms")]
    pub constraint_subject_preferred_rooms: Option<Vec<ConstraintSubjectPreferredRooms>>,
    #[serde(rename = "ConstraintStudentsSetMinGapsBetweenRoomChanges")]
    pub constraint_students_set_min_gaps_between_room_changes: Option<Vec<ConstraintStudentsSetMinGapsBetweenRoomChanges>>,
    #[serde(rename = "ConstraintStudentsSetHomeRooms")]
    pub constraint_students_set_home_rooms: Option<Vec<ConstraintStudentsSetHomeRooms>>,
    #[serde(rename = "ConstraintStudentsSetMinGapsBetweenBuildingChanges")]
    pub constraint_students_set_min_gaps_between_building_changes: Option<Vec<ConstraintStudentsSetMinGapsBetweenBuildingChanges>>,
    #[serde(rename = "ConstraintStudentsSetMaxRoomChangesPerRealDay")]
    pub constraint_students_set_max_room_changes_per_real_day: Option<Vec<ConstraintStudentsSetMaxRoomChangesPerRealDay>>,
    #[serde(rename = "ConstraintActivitiesSameRoomIfConsecutive")]
    pub constraint_activities_same_room_if_consecutive: Option<Vec<ConstraintActivitiesSameRoomIfConsecutive>>,
    #[serde(rename = "ConstraintRoomNotAvailableTimes")]
    pub constraint_room_not_available_times: Option<Vec<ConstraintRoomNotAvailableTimes>>,
    #[serde(rename = "ConstraintTeacherRoomNotAvailableTimes")]
    pub constraint_teacher_room_not_available_times: Option<ConstraintTeacherRoomNotAvailableTimes>,
    #[serde(rename = "ConstraintTeachersMaxRoomChangesPerRealDay")]
    pub constraint_teachers_max_room_changes_per_real_day: Option<ConstraintTeachersMaxRoomChangesPerRealDay>,
    #[serde(rename = "ConstraintTeacherMaxRoomChangesPerRealDay")]
    pub constraint_teacher_max_room_changes_per_real_day: Option<ConstraintTeacherMaxRoomChangesPerRealDay>,
    #[serde(rename = "ConstraintActivityTagPreferredRooms")]
    pub constraint_activity_tag_preferred_rooms: Option<Vec<ConstraintActivityTagPreferredRooms>>,
    #[serde(rename = "ConstraintTeachersMaxBuildingChangesPerWeek")]
    pub constraint_teachers_max_building_changes_per_week: Option<ConstraintTeachersMaxBuildingChangesPerWeek>,
    #[serde(rename = "ConstraintTeacherHomeRooms")]
    pub constraint_teacher_home_rooms: Option<Vec<ConstraintTeacherHomeRooms>>,
    #[serde(rename = "ConstraintTeachersMaxBuildingChangesPerDay")]
    pub constraint_teachers_max_building_changes_per_day: Option<ConstraintTeachersMaxBuildingChangesPerDay>,
    #[serde(rename = "ConstraintActivitiesOccupyMaxDifferentRooms")]
    pub constraint_activities_occupy_max_different_rooms: Option<Vec<ConstraintActivitiesOccupyMaxDifferentRooms>>,
    #[serde(rename = "ConstraintTeachersMaxRoomChangesPerDay")]
    pub constraint_teachers_max_room_changes_per_day: Option<ConstraintTeachersMaxRoomChangesPerDay>,
    #[serde(rename = "ConstraintTeacherMaxRoomChangesPerDay")]
    pub constraint_teacher_max_room_changes_per_day: Option<ConstraintTeacherMaxRoomChangesPerDay>,
    #[serde(rename = "ConstraintStudentsSetMaxBuildingChangesPerDay")]
    pub constraint_students_set_max_building_changes_per_day: Option<Vec<ConstraintStudentsSetMaxBuildingChangesPerDay>>,
    #[serde(rename = "ConstraintActivityTagPreferredRoom")]
    pub constraint_activity_tag_preferred_room: Option<Vec<ConstraintActivityTagPreferredRoom>>,
    #[serde(rename = "ConstraintStudentsMaxBuildingChangesPerDay")]
    pub constraint_students_max_building_changes_per_day: Option<ConstraintStudentsMaxBuildingChangesPerDay>,
    #[serde(rename = "ConstraintStudentsMinGapsBetweenBuildingChanges")]
    pub constraint_students_min_gaps_between_building_changes: Option<ConstraintStudentsMinGapsBetweenBuildingChanges>,
    #[serde(rename = "ConstraintStudentsMaxBuildingChangesPerWeek")]
    pub constraint_students_max_building_changes_per_week: Option<ConstraintStudentsMaxBuildingChangesPerWeek>,
    #[serde(rename = "ConstraintTeacherMaxBuildingChangesPerDay")]
    pub constraint_teacher_max_building_changes_per_day: Option<Vec<ConstraintTeacherMaxBuildingChangesPerDay>>,
    #[serde(rename = "ConstraintTeacherMinGapsBetweenBuildingChanges")]
    pub constraint_teacher_min_gaps_between_building_changes: Option<Vec<ConstraintTeacherMinGapsBetweenBuildingChanges>>,
    #[serde(rename = "ConstraintTeacherMaxBuildingChangesPerWeek")]
    pub constraint_teacher_max_building_changes_per_week: Option<Vec<ConstraintTeacherMaxBuildingChangesPerWeek>>,
    #[serde(rename = "ConstraintSubjectActivityTagPreferredRoom")]
    pub constraint_subject_activity_tag_preferred_room: Option<Vec<ConstraintSubjectActivityTagPreferredRoom>>,
    #[serde(rename = "ConstraintSubjectActivityTagPreferredRooms")]
    pub constraint_subject_activity_tag_preferred_rooms: Option<Vec<ConstraintSubjectActivityTagPreferredRooms>>,
    #[serde(rename = "ConstraintTeachersMinGapsBetweenBuildingChanges")]
    pub constraint_teachers_min_gaps_between_building_changes: Option<ConstraintTeachersMinGapsBetweenBuildingChanges>,
    #[serde(rename = "ConstraintRoomsMaxActivitiesPerTeacher")]
    pub constraint_rooms_max_activities_per_teacher: Option<ConstraintRoomsMaxActivitiesPerTeacher>,
    #[serde(rename = "ConstraintRoomMaxActivitiesPerTeacher")]
    pub constraint_room_max_activities_per_teacher: Option<Vec<ConstraintRoomMaxActivitiesPerTeacher>>,
    #[serde(rename = "ConstraintBuildingMinActivitiesInEachAvailableTimeSlot")]
    pub constraint_building_min_activities_in_each_available_time_slot: Option<Vec<ConstraintBuildingMinActivitiesInEachAvailableTimeSlot>>,
    #[serde(rename = "ConstraintBuildingsMinActivitiesInEachAvailableTimeSlot")]
    pub constraint_buildings_min_activities_in_each_available_time_slot: Option<ConstraintBuildingsMinActivitiesInEachAvailableTimeSlot>,
    #[serde(rename = "ConstraintRoomsMaxActivityTagsPerDayFromSet")]
    pub constraint_rooms_max_activity_tags_per_day_from_set: Option<ConstraintRoomsMaxActivityTagsPerDayFromSet>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintBasicCompulsorySpace {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredRoom {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: String,
    #[serde(rename = "Room")]
    pub room: String,
    #[serde(rename = "Permanently_Locked")]
    pub permanently_locked: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
    #[serde(rename = "Number_of_Real_Rooms")]
    pub number_of_real_rooms: Option<String>,
    #[serde(rename = "Real_Room")]
    pub real_room: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityPreferredRooms {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: String,
    #[serde(rename = "Number_of_Preferred_Rooms")]
    pub number_of_preferred_rooms: String,
    #[serde(rename = "Preferred_Room")]
    pub preferred_room: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherHomeRoom {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Room")]
    pub room: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetHomeRoom {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Room")]
    pub room: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubjectPreferredRoom {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Subject")]
    pub subject: String,
    #[serde(rename = "Room")]
    pub room: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubjectPreferredRooms {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Subject")]
    pub subject: String,
    #[serde(rename = "Number_of_Preferred_Rooms")]
    pub number_of_preferred_rooms: String,
    #[serde(rename = "Preferred_Room")]
    pub preferred_room: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMinGapsBetweenRoomChanges {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Min_Gaps_Between_Room_Changes")]
    pub min_gaps_between_room_changes: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetHomeRooms {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Number_of_Preferred_Rooms")]
    pub number_of_preferred_rooms: String,
    #[serde(rename = "Preferred_Room")]
    pub preferred_room: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMinGapsBetweenBuildingChanges {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Min_Gaps_Between_Building_Changes")]
    pub min_gaps_between_building_changes: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsSetMinGapsBetweenBuildingChangesComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMinGapsBetweenBuildingChangesComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxRoomChangesPerRealDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Max_Room_Changes_Per_Day")]
    pub max_room_changes_per_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsSetMaxRoomChangesPerRealDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxRoomChangesPerRealDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesSameRoomIfConsecutive {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivitiesSameRoomIfConsecutiveComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesSameRoomIfConsecutiveComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintRoomNotAvailableTimes {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Room")]
    pub room: String,
    #[serde(rename = "Number_of_Not_Available_Times")]
    pub number_of_not_available_times: String,
    #[serde(rename = "Not_Available_Time")]
    pub not_available_time: Option<Vec<ConstraintRoomNotAvailableTimesNotAvailableTime>>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintRoomNotAvailableTimesComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintRoomNotAvailableTimesNotAvailableTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Day")]
    pub day: String,
    #[serde(rename = "Hour")]
    pub hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintRoomNotAvailableTimesComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherRoomNotAvailableTimes {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Room")]
    pub room: String,
    #[serde(rename = "Number_of_Not_Available_Times")]
    pub number_of_not_available_times: String,
    #[serde(rename = "Not_Available_Time")]
    pub not_available_time: Vec<ConstraintTeacherRoomNotAvailableTimesNotAvailableTime>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherRoomNotAvailableTimesComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherRoomNotAvailableTimesNotAvailableTime {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Day")]
    pub day: String,
    #[serde(rename = "Hour")]
    pub hour: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherRoomNotAvailableTimesComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxRoomChangesPerRealDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Room_Changes_Per_Day")]
    pub max_room_changes_per_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxRoomChangesPerRealDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxRoomChangesPerRealDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxRoomChangesPerRealDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Max_Room_Changes_Per_Day")]
    pub max_room_changes_per_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxRoomChangesPerRealDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxRoomChangesPerRealDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityTagPreferredRooms {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Number_of_Preferred_Rooms")]
    pub number_of_preferred_rooms: String,
    #[serde(rename = "Preferred_Room")]
    pub preferred_room: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivityTagPreferredRoomsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityTagPreferredRoomsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxBuildingChangesPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Building_Changes_Per_Week")]
    pub max_building_changes_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxBuildingChangesPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxBuildingChangesPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherHomeRooms {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Number_of_Preferred_Rooms")]
    pub number_of_preferred_rooms: String,
    #[serde(rename = "Preferred_Room")]
    pub preferred_room: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherHomeRoomsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherHomeRoomsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxBuildingChangesPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Building_Changes_Per_Day")]
    pub max_building_changes_per_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxBuildingChangesPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxBuildingChangesPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesOccupyMaxDifferentRooms {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Max_Number_of_Different_Rooms")]
    pub max_number_of_different_rooms: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivitiesOccupyMaxDifferentRoomsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivitiesOccupyMaxDifferentRoomsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxRoomChangesPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Room_Changes_Per_Day")]
    pub max_room_changes_per_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMaxRoomChangesPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMaxRoomChangesPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxRoomChangesPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Max_Room_Changes_Per_Day")]
    pub max_room_changes_per_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxRoomChangesPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxRoomChangesPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxBuildingChangesPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Students")]
    pub students: String,
    #[serde(rename = "Max_Building_Changes_Per_Day")]
    pub max_building_changes_per_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsSetMaxBuildingChangesPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsSetMaxBuildingChangesPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityTagPreferredRoom {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Room")]
    pub room: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintActivityTagPreferredRoomComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintActivityTagPreferredRoomComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxBuildingChangesPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Building_Changes_Per_Day")]
    pub max_building_changes_per_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxBuildingChangesPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxBuildingChangesPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinGapsBetweenBuildingChanges {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Min_Gaps_Between_Building_Changes")]
    pub min_gaps_between_building_changes: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMinGapsBetweenBuildingChangesComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMinGapsBetweenBuildingChangesComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxBuildingChangesPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Building_Changes_Per_Week")]
    pub max_building_changes_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintStudentsMaxBuildingChangesPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintStudentsMaxBuildingChangesPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxBuildingChangesPerDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Max_Building_Changes_Per_Day")]
    pub max_building_changes_per_day: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxBuildingChangesPerDayComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxBuildingChangesPerDayComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinGapsBetweenBuildingChanges {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Min_Gaps_Between_Building_Changes")]
    pub min_gaps_between_building_changes: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMinGapsBetweenBuildingChangesComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMinGapsBetweenBuildingChangesComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxBuildingChangesPerWeek {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Teacher")]
    pub teacher: String,
    #[serde(rename = "Max_Building_Changes_Per_Week")]
    pub max_building_changes_per_week: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeacherMaxBuildingChangesPerWeekComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeacherMaxBuildingChangesPerWeekComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubjectActivityTagPreferredRoom {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Subject")]
    pub subject: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Room")]
    pub room: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintSubjectActivityTagPreferredRoomComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubjectActivityTagPreferredRoomComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubjectActivityTagPreferredRooms {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Subject")]
    pub subject: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: String,
    #[serde(rename = "Number_of_Preferred_Rooms")]
    pub number_of_preferred_rooms: String,
    #[serde(rename = "Preferred_Room")]
    pub preferred_room: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintSubjectActivityTagPreferredRoomsComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintSubjectActivityTagPreferredRoomsComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinGapsBetweenBuildingChanges {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Min_Gaps_Between_Building_Changes")]
    pub min_gaps_between_building_changes: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintTeachersMinGapsBetweenBuildingChangesComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintTeachersMinGapsBetweenBuildingChangesComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintRoomsMaxActivitiesPerTeacher {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Max_Activities_Per_Teacher")]
    pub max_activities_per_teacher: String,
    #[serde(rename = "Keep_Same_Room_In_A_Building")]
    pub keep_same_room_in_a_building: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintRoomsMaxActivitiesPerTeacherComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintRoomsMaxActivitiesPerTeacherComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintRoomMaxActivitiesPerTeacher {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Room")]
    pub room: String,
    #[serde(rename = "Max_Activities_Per_Teacher")]
    pub max_activities_per_teacher: String,
    #[serde(rename = "Keep_Same_Room_In_A_Building")]
    pub keep_same_room_in_a_building: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintRoomMaxActivitiesPerTeacherComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintRoomMaxActivitiesPerTeacherComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintBuildingMinActivitiesInEachAvailableTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Building")]
    pub building: String,
    #[serde(rename = "Min_Activities")]
    pub min_activities: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintBuildingMinActivitiesInEachAvailableTimeSlotComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintBuildingMinActivitiesInEachAvailableTimeSlotComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintBuildingsMinActivitiesInEachAvailableTimeSlot {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Min_Activities")]
    pub min_activities: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintBuildingsMinActivitiesInEachAvailableTimeSlotComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintBuildingsMinActivitiesInEachAvailableTimeSlotComments {
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintRoomsMaxActivityTagsPerDayFromSet {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Weight_Percentage")]
    pub weight_percentage: String,
    #[serde(rename = "Number_of_Activity_Tags")]
    pub number_of_activity_tags: String,
    #[serde(rename = "Activity_Tag")]
    pub activity_tag: Vec<String>,
    #[serde(rename = "Maximum_Allowed_Activity_Tags")]
    pub maximum_allowed_activity_tags: String,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: ConstraintRoomsMaxActivityTagsPerDayFromSetComments,
}

#[derive(Serialize, Deserialize)]
pub struct ConstraintRoomsMaxActivityTagsPerDayFromSetComments {
}

#[derive(Serialize, Deserialize)]
pub struct TimetableGenerationOptionsList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "GroupActivitiesInInitialOrder")]
    pub group_activities_in_initial_order: Option<Vec<GroupActivitiesInInitialOrder>>,
}

#[derive(Serialize, Deserialize)]
pub struct GroupActivitiesInInitialOrder {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Number_of_Activities")]
    pub number_of_activities: String,
    #[serde(rename = "Activity_Id")]
    pub activity_id: Vec<String>,
    #[serde(rename = "Active")]
    pub active: String,
    #[serde(rename = "Comments")]
    pub comments: String,
}

#[derive(Serialize, Deserialize)]
pub struct RealDaysList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Number_of_Real_Days")]
    pub number_of_real_days: String,
    #[serde(rename = "Real_Day")]
    pub real_day: Vec<RealDay>,
}

#[derive(Serialize, Deserialize)]
pub struct RealDay {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Long_Name")]
    pub long_name: String,
}

#[derive(Serialize, Deserialize)]
pub struct RealHoursList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Number_of_Real_Hours")]
    pub number_of_real_hours: String,
    #[serde(rename = "Real_Hour")]
    pub real_hour: Vec<RealHour>,
}

#[derive(Serialize, Deserialize)]
pub struct RealHour {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Long_Name")]
    pub long_name: String,
}

#[derive(Serialize, Deserialize)]
pub struct ExceptionTeachersOneDayList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Teacher")]
    pub teacher: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize)]
pub struct ExceptionTeachersTwoDaysList {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Teacher")]
    pub teacher: Option<Vec<String>>,
}

