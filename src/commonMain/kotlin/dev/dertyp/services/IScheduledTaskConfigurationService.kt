package dev.dertyp.services

import dev.dertyp.data.RequiresAdmin
import dev.dertyp.data.TaskConfiguration
import dev.dertyp.data.TaskOverview
import dev.dertyp.rpc.annotations.RestGet
import dev.dertyp.rpc.annotations.RpcDoc
import dev.dertyp.rpc.annotations.RpcParamDoc
import kotlinx.coroutines.flow.Flow
import kotlinx.rpc.annotations.Rpc

@Rpc
@RpcDoc("Management of background task configurations.")
interface IScheduledTaskConfigurationService {
    @RequiresAdmin
    @RpcDoc("Retrieve all background task configurations.", errors = ["SecurityException"])
    suspend fun getConfigurations(): List<TaskConfiguration>

    @RequiresAdmin
    @RpcDoc("Update a task configuration.", errors = ["SecurityException", "IllegalArgumentException"])
    suspend fun updateConfiguration(configuration: TaskConfiguration)

    @RequiresAdmin
    @RestGet
    @RpcDoc("Stream real-time updates for all background task configurations.", errors = ["SecurityException"])
    fun observeConfigurations(): Flow<List<TaskConfiguration>>

    @RequiresAdmin
    @RpcDoc("Manually trigger a background task by its unique key.", errors = ["SecurityException"])
    suspend fun triggerTask(key: String): Boolean

    @RequiresAdmin
    @RpcDoc(
        "Retrieve the live state of every background task: schedule, next run, current run and recent runs.",
        errors = ["SecurityException"]
    )
    suspend fun getTaskOverview(): List<TaskOverview>

    @RequiresAdmin
    @RestGet
    @RpcDoc("Stream real-time updates of the live state of every background task.", errors = ["SecurityException"])
    fun observeTaskOverview(): Flow<List<TaskOverview>>

    @RequiresAdmin
    @RpcDoc(
        "Cancel the running background task with the given key. Returns false if the task is not running.",
        errors = ["SecurityException"]
    )
    suspend fun cancelTask(@RpcParamDoc("The unique key of the task to cancel.") key: String): Boolean
}
