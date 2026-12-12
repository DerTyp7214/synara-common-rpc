package dev.dertyp.services

import dev.dertyp.PlatformUUID
import dev.dertyp.data.ListenBackupConfig
import dev.dertyp.data.ListenBackupConnectionTest
import dev.dertyp.data.ListenBackupRemoteServer
import dev.dertyp.data.ListenBackupRestoreResult
import dev.dertyp.data.ListenBackupState
import dev.dertyp.data.RequiresAdmin
import dev.dertyp.rpc.annotations.RestGet
import dev.dertyp.rpc.annotations.RestPost
import dev.dertyp.rpc.annotations.RpcDoc
import dev.dertyp.rpc.annotations.RpcParamDoc
import kotlinx.coroutines.flow.Flow
import kotlinx.rpc.annotations.Rpc

@Rpc
@RpcDoc("Configure and control the backup of server-side listens to a remote listen-backup receiver.")
interface IListenBackupService {
    @RequiresAdmin
    @RestGet
    @RpcDoc("Get the current backup configuration and sync state.", errors = ["SecurityException"])
    suspend fun getState(): ListenBackupState

    @RequiresAdmin
    @RestGet
    @RpcDoc(
        "Stream the backup state, re-emitting whenever the configuration or sync progress changes.",
        errors = ["SecurityException"]
    )
    fun observeState(): Flow<ListenBackupState>

    @RequiresAdmin
    @RpcDoc("Update the backup configuration.", errors = ["SecurityException", "IllegalArgumentException"])
    suspend fun updateConfig(
        @RpcParamDoc("The new configuration. A null key keeps the stored key.") config: ListenBackupConfig
    ): ListenBackupState

    @RequiresAdmin
    @RestPost
    @RpcDoc("Probe a receiver. Uses the stored configuration when no config is given.", errors = ["SecurityException"])
    suspend fun testConnection(
        @RpcParamDoc("Configuration to probe. Null uses the stored configuration.") config: ListenBackupConfig? = null
    ): ListenBackupConnectionTest

    @RequiresAdmin
    @RestPost
    @RpcDoc(
        "Run a backup sync now and return the resulting state.",
        errors = ["SecurityException", "IllegalStateException"]
    )
    suspend fun syncNow(): ListenBackupState

    @RequiresAdmin
    @RestPost
    @RpcDoc("Reset the sync cursor so the next run re-pushes every local listen.", errors = ["SecurityException"])
    suspend fun resetCursor(): ListenBackupState

    @RequiresAdmin
    @RestGet
    @RpcDoc(
        "List the servers whose listens the configured receiver holds.",
        errors = ["SecurityException", "IllegalStateException"]
    )
    suspend fun listRemoteServers(): List<ListenBackupRemoteServer>

    @RequiresAdmin
    @RestPost
    @RpcDoc(
        "Restore listens from the receiver into this server. Listens whose id already exists are left unchanged.",
        errors = ["SecurityException", "IllegalArgumentException", "IllegalStateException"]
    )
    suspend fun restore(
        @RpcParamDoc("Server id whose listens are restored. Null restores the listens of this server.")
        sourceServerId: PlatformUUID? = null,
        @RpcParamDoc("User that receives listens of users that do not exist on this server. Null skips those listens.")
        unknownUserTarget: PlatformUUID? = null,
        @RpcParamDoc("Whether this server takes over the source server id for later backups.")
        adoptServerId: Boolean = false,
    ): ListenBackupRestoreResult
}
