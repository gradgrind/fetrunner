# Ideas for a new Solver

## Prebuilt activity clusters

The idea here is to collect groups of activities (called "clusters" here) which are bound by hard constraints and to determine sets of slots in which they can be placed. These clusters are then placed as a whole. It is hoped that breaking the placement process into smaller units can increase the overall efficiency of the algorithm.

### Constraints to consider

Only those constraints which can be immediately, locally, evaluated can be used here. Constraints like max-activities-per-day can't be used because they depend on activity placements outside of the cluster. Also, only hard constraints are used.

`FET` has very many constraint types, which have evolved over the years. It is unrealistic to expect to copy/cover all of them, and for many purposes this would be unnecessary. I will try to concentrate on a core set of fundamental constraints which are frequently used. The program should be structured in such a way that it is fairly easy to add new constraints as required, without significant changes to the existing structures.

 - ? ACTIVITIES_NOT_OVERLAPPING
 - ? ACTIVITIES_OVERLAP_COMPLETELY_OR_DO_NOT_OVERLAP
 - ACTIVITIES_PREFERRED_STARTING_TIMES
 - ACTIVITIES_PREFERRED_TIME_SLOTS
 - ACTIVITIES_SAME_STARTING_DAY
 - ACTIVITIES_SAME_STARTING_HOUR
 - ACTIVITIES_SAME_STARTING_TIME
 - ? ACTIVITY_BEGINS_STUDENTS_DAY
 - ? ACTIVITY_BEGINS_TEACHERS_DAY
 - ACTIVITY_PREFERRED_DAY
 - ACTIVITY_PREFERRED_STARTING_TIME
 - ACTIVITY_PREFERRED_STARTING_TIMES
 - ACTIVITY_PREFERRED_TIME_SLOTS
 - MAX_DAYS_BETWEEN_ACTIVITIES
 - ? MAX_DAYS_BETWEEN_EACH_PAIR_OF_CONSECUTIVE_ACTIVITIES
 - MIN_DAYS_BETWEEN_ACTIVITIES
 - MIN_GAPS_BETWEEN_ACTIVITIES
 - ? STUDENTS_INTERVAL_MAX_DAYS_PER_WEEK
 - ? STUDENTS_MAX_HOURS_DAILY_IN_INTERVAL
 - ? STUDENTS_MIN_GAPS_BETWEEN_ACTIVITY_TAG
 - ? STUDENTS_MIN_GAPS_BETWEEN_ORDERED_PAIR_OF_ACTIVITY_TAGS
 - ? STUDENTS_SET_INTERVAL_MAX_DAYS_PER_WEEK
 - ? STUDENTS_SET_MAX_HOURS_DAILY_IN_INTERVAL
 - ? STUDENTS_SET_MIN_GAPS_BETWEEN_ACTIVITY_TAG
 - ? STUDENTS_SET_MIN_GAPS_BETWEEN_ORDERED_PAIR_OF_ACTIVITY_TAGS
 - STUDENTS_SET_NOT_AVAILABLE_TIMES
 - ? TEACHERS_INTERVAL_MAX_DAYS_PER_WEEK
 - ? TEACHERS_MAX_HOURS_DAILY_IN_INTERVAL
 - ? TEACHERS_MIN_GAPS_BETWEEN_ACTIVITY_TAG
 - ? TEACHERS_MIN_GAPS_BETWEEN_ORDERED_PAIR_OF_ACTIVITY_TAGS
 - ? TEACHERS_NO_TWO_CONSECUTIVE_DAYS
 - ? TEACHER_INTERVAL_MAX_DAYS_PER_WEEK
 - ? TEACHER_MAX_HOURS_DAILY_IN_INTERVAL
 - ? TEACHER_MIN_GAPS_BETWEEN_ACTIVITY_TAG
 - ? TEACHER_MIN_GAPS_BETWEEN_ORDERED_PAIR_OF_ACTIVITY_TAGS
 - TEACHER_NOT_AVAILABLE_TIMES
 - ? TEACHER_NO_TWO_CONSECUTIVE_DAYS
 - ? THREE_ACTIVITIES_GROUPED
 - ? TWO_ACTIVITIES_CONSECUTIVE
 - ? TWO_ACTIVITIES_GROUPED
 - ? TWO_ACTIVITIES_ORDERED
 - ? TWO_ACTIVITIES_ORDERED_IF_SAME_DAY
 - ? TWO_SETS_OF_ACTIVITIES_ORDERED

Some constraints can be handled exclusively in the clusters, reducing the number of placement possibilities. Primarily that is the not-available constraints (teacher, student and, perhaps, room), which don't alone add any activities to the clusters. Other constraints relating activities to each other, such as "MIN_DAYS_BETWEEN_ACTIVITIES" (see comment below), can be handled in clusters and can reduce the number of constraint evaluations by pre-selecting possible slot combinations.

A major consideration is the size of a cluster. The set of posible cluster placements will tend to grow exponentially with the number of activities, so the time taken to build a cluster and the space required to store its possible placements limits the number of activities that can be pulled in. Perhaps the constraints could be prioritized and added one-by-one until some predefined limit has been reached?

The constraints implemented in the cluster should not be tested later, so these would need to be recorded. This could, however, get a bit complicated and confusing if some clusters leave constraints unimplemeted which other clusters include. So it might be better to decide globally which constraints to implement in clusters. If it doesn't take too long, this might be determined on a trial-and-error basis, extending the clusters until a problem arises?

One tricky constraint is "MIN_DAYS_BETWEEN_ACTIVITIES" with its additional qualifier "If two activities are on the same day, make them consecutive". The description does not make completely clear how this constraint behaves. For the clusters, only the 100% weight is relevant, and I assume that this renders the qualifier irrelevant, that the activities _must_ be on different days. But this is not clearly stated – it would be better if the toggle was disabled when the weight is set to 100%. For other weights, I assume that when the toggle is set a failure to fulfil the main constraint means that the activities must be consecutive, though, again, this is not clearly stated.

## Running checks

Some constraints can probably only be evaluated when the timetable is complete, but there are some that could perhaps be done at intervals during construction, in order to catch situations which are unacceptable rather than letting them run to some sort of conclusion. If the time they save is less than their own processing time, it would be worth using them. However, it is probably difficult to judge their effectiveness, as the remaining time of a process line is unknown, and by backtracking it might itself remove the problem (as a side-effiect).

Perhaps the simplest approach would be to run this set of constraint evaluations after every cluster is added, but if that is too much it could be done less frequently.