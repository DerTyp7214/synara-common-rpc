package dev.dertyp.data

import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import kotlinx.serialization.Serializable

@Serializable
@ModelDoc("Severity of a health check.")
enum class HealthStatus {
    @FieldDoc("Everything works as expected.")
    OK,
    @FieldDoc("Something needs attention, for example a task that is overdue, stuck or disabled.")
    WARNING,
    @FieldDoc("The most recent run failed.")
    ERROR
}

@Serializable
@ModelDoc("Result of the health check of one backup.")
data class HealthCheck(
    @FieldDoc("The outcome of the check.")
    val status: HealthStatus,
    @FieldDoc("Unix timestamp of when the most recent run started, null if no run is recorded.")
    val lastRunAt: Long?,
    @FieldDoc("Unix timestamp of when the most recent successful run finished, null if no successful run is recorded.")
    val lastSuccessAt: Long?,
    @FieldDoc("Why the check is not OK, null when it is.")
    val message: String?
)

@Serializable
@ModelDoc("Result of the health check of one background task.")
data class TaskHealthCheck(
    @FieldDoc("The unique key of the task.")
    val key: String,
    @FieldDoc("The outcome of the check.")
    val status: HealthStatus,
    @FieldDoc("Unix timestamp of when the most recent run started, null if no run is recorded.")
    val lastRunAt: Long?,
    @FieldDoc("Unix timestamp of when the most recent successful run finished, null if no successful run is recorded.")
    val lastSuccessAt: Long?,
    @FieldDoc("Why the check is not OK, null when it is.")
    val message: String?
)

@Serializable
@ModelDoc("Health of the server backups.")
data class BackupHealth(
    @FieldDoc("The full system backup.")
    val database: HealthCheck,
    @FieldDoc("The backup of the playlists of all users.")
    val userPlaylists: HealthCheck,
    @FieldDoc("The backup of the listen history.")
    val listens: HealthCheck
)

@Serializable
@ModelDoc("Health of the backups and background tasks of the server.")
data class AdminHealthReport(
    @FieldDoc("The most severe status of all checks in this report.")
    val status: HealthStatus,
    @FieldDoc("The health of each backup.")
    val backups: BackupHealth,
    @FieldDoc("The health of every other enabled background task.")
    val tasks: List<TaskHealthCheck>
)
