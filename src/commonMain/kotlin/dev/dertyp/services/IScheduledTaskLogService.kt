package dev.dertyp.services

import dev.dertyp.data.AdminHealthReport
import dev.dertyp.data.RequiresAdmin
import dev.dertyp.data.ScheduledTaskLog
import dev.dertyp.rpc.annotations.RestGet
import dev.dertyp.rpc.annotations.RpcDoc
import kotlinx.coroutines.flow.Flow
import kotlinx.rpc.annotations.Rpc

@Rpc
@RpcDoc("Monitoring and tracking of background scheduled tasks.")
interface IScheduledTaskLogService {
    @RequiresAdmin
    @RpcDoc(
        "Retrieve a snapshot of the most recent background task logs grouped by task name.",
        errors = ["SecurityException"]
    )
    suspend fun getGroupedLogs(): Map<String, List<ScheduledTaskLog>>

    @RequiresAdmin
    @RestGet
    @RpcDoc("Stream real-time updates for all background task progress and completion.", errors = ["SecurityException"])
    fun observeGroupedLogs(): Flow<Map<String, List<ScheduledTaskLog>>>

    @RequiresAdmin
    @RpcDoc(
        "Retrieve the health of the server backups and of every other enabled background task.",
        errors = ["SecurityException"]
    )
    suspend fun getHealthReport(): AdminHealthReport
}
