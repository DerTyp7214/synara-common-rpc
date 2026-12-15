@file:UseContextualSerialization(PlatformUUID::class)

package dev.dertyp.data

import dev.dertyp.PlatformUUID
import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import kotlinx.serialization.Serializable
import kotlinx.serialization.UseContextualSerialization

@Serializable
@ModelDoc("How a background task is started.")
enum class TaskKind {
    @FieldDoc("The task runs on a cron schedule.")
    CRON,
    @FieldDoc("The task runs at a fixed interval.")
    INTERVAL,
    @FieldDoc("The task runs after another task completes.")
    AFTER_TASK,
    @FieldDoc("The task only runs when an administrator starts it.")
    MANUAL,
    @FieldDoc("The task is queued to run once.")
    ONE_OFF,
    @FieldDoc("The task runs when an internal event is signalled.")
    EVENT
}

@Serializable
@ModelDoc("A finished run of a background task.")
data class TaskRunSummary(
    @FieldDoc("The final status of the run.")
    val status: TaskStatus,
    @FieldDoc("Unix timestamp in milliseconds of when the run started.")
    val startTime: Long,
    @FieldDoc("Unix timestamp in milliseconds of when the run ended.")
    val endTime: Long,
    @FieldDoc("Summary message of the run, for example the error of a failed run.")
    val message: String?
)

@Serializable
@ModelDoc("The live state of one background task: its schedule, its current run and its recent runs.")
data class TaskOverview(
    @FieldDoc("The unique key of the task, null for queued tasks without a key.")
    val key: String?,
    @FieldDoc("The identifier of the queued entry for tasks without a key, null for tasks with a key.")
    val id: PlatformUUID?,
    @FieldDoc("A human-readable name for the task.")
    val name: String,
    @FieldDoc("How the task is started.")
    val kind: TaskKind,
    @FieldDoc("Whether the task is enabled and will be scheduled.")
    val enabled: Boolean,
    @FieldDoc("The configured trigger of the task, null for tasks without a configuration.")
    val trigger: TriggerDefinition?,
    @FieldDoc("What the task waits for: the key of the task it runs after, or a hook id such as hook:LibraryIndexed. Null if it waits for nothing.")
    val dependsOn: String?,
    @FieldDoc("Unix timestamp in milliseconds of the next scheduled run, null if no run is scheduled.")
    val nextRunAt: Long?,
    @FieldDoc("Estimated Unix timestamp in milliseconds of the next run of a task that runs after another task, null if it cannot be estimated.")
    val estimatedNextRunAt: Long?,
    @FieldDoc("The run in progress, null if the task is not running.")
    val running: ScheduledTaskLog?,
    @FieldDoc("The most recent finished runs, newest first, at most ten.")
    val recentRuns: List<TaskRunSummary>,
    @FieldDoc("The health check of the task, null if the task is not checked.")
    val health: TaskHealthCheck?
)
