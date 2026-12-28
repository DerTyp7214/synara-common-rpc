package dev.dertyp.data

import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import kotlinx.serialization.Serializable

@Serializable
@ModelDoc("Files and directories to index without scanning the whole library.")
data class IndexPathsRequest(
    @FieldDoc(
        "Absolute paths of files or directories. Each must exist and resolve, after normalising and following " +
            "symlinks, inside a configured library root: the tracks, secondary tracks, playlists or custom audio " +
            "path, or the tracks or playlists path of an enabled plugin indexer.",
    )
    val paths: List<String>,
)
