package dev.dertyp

import dev.dertyp.data.IndexPathsRequest
import dev.dertyp.data.RequiresAdmin
import dev.dertyp.rpc.annotations.RpcDoc
import dev.dertyp.rpc.annotations.RpcParamDoc
import kotlinx.coroutines.flow.Flow
import kotlinx.rpc.annotations.Rpc

@Rpc
@RpcDoc("Local file system media scanning.")
interface IIndexer {
    @RequiresAdmin
    @RpcDoc("Start indexing files in the media library and stream progress updates.")
    fun start(): Flow<String>

    @RequiresAdmin
    @RpcDoc(
        "Index only the given files and directories and stream progress updates. Paths under the folders of a " +
            "plugin indexer are indexed by that plugin, as in a full scan. A path that does not exist or lies " +
            "outside the library roots rejects the whole request.",
    )
    fun indexPaths(
        @RpcParamDoc("The files and directories to index.") request: IndexPathsRequest,
    ): Flow<String>
}
