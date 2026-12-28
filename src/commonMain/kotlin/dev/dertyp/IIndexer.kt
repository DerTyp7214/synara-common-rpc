package dev.dertyp

import dev.dertyp.data.RequiresAdmin
import dev.dertyp.rpc.annotations.RestBody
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
        @RestBody
        @RpcParamDoc(
            "Absolute paths of files or directories. Each must exist and resolve, after normalising and following " +
                "symlinks, inside a configured library root: the tracks, secondary tracks, playlists or custom audio " +
                "path, or the tracks or playlists path of an enabled plugin indexer. On REST the request body is the " +
                "JSON array of paths.",
        )
        paths: List<String>,
    ): Flow<String>
}
