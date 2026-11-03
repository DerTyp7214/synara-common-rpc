package dev.dertyp.data

import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import kotlinx.serialization.Serializable

@Serializable
@ModelDoc("How the top songs of an artist are ranked. GLOBAL_LISTENS ranks by the listen count across all listeners, songs without one come last. OWN_LISTENS ranks by the current user's own listen count.")
enum class ArtistTopSongOrder { GLOBAL_LISTENS, OWN_LISTENS }

@Serializable
@ModelDoc("A library song of an artist with its popularity across all listeners and the current user's own listen count.")
data class ArtistTopSong(
    @FieldDoc("The library song.")
    val song: UserSong,
    @FieldDoc("Total listen count of the song across all listeners, or null if unknown.")
    val globalListenCount: Long?,
    @FieldDoc("Number of distinct listeners of the song, or null if unknown.")
    val globalUserCount: Long?,
    @FieldDoc("Deduplicated listen count of the current user, including the listens of accounts linked for listen sharing.")
    val ownListenCount: Long,
)
