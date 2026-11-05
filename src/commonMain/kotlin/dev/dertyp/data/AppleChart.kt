package dev.dertyp.data

import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import kotlinx.serialization.Serializable

@Serializable
@ModelDoc("The kind of an Apple Music chart. SONGS is the chart of the most played songs. ALBUMS is the chart of the most played albums.")
enum class AppleChartKind { SONGS, ALBUMS }

@Serializable
@ModelDoc("One entry of an Apple Music chart, with the matching library song or album when the library has it.")
data class AppleChartEntry(
    @FieldDoc("Position in the chart, starting at 1.")
    val rank: Int,
    @FieldDoc("Apple Music id of the song or album.")
    val appleId: String,
    @FieldDoc("Title of the song or album.")
    val name: String,
    @FieldDoc("Artist name as shown in the chart.")
    val artistName: String,
    @FieldDoc("Release date as an ISO date (yyyy-MM-dd), or null if unknown.")
    val releaseDate: String?,
    @FieldDoc("URL of the cover art, or null if there is none.")
    val artworkUrl: String?,
    @FieldDoc("Apple Music URL of the song or album. It can be passed to the import service to import an entry that is not in the library.")
    val url: String,
    @FieldDoc("Genre names of the entry.")
    val genres: List<String>,
    @FieldDoc("The matching library song for a song chart, or null if the library does not have it.")
    val song: UserSong?,
    @FieldDoc("The matching library album for an album chart, or null if the library does not have it.")
    val album: Album?,
)

@Serializable
@ModelDoc("The current Apple Music chart of a country.")
data class AppleChart(
    @FieldDoc("Two-letter country code of the chart, in lower case.")
    val country: String,
    @FieldDoc("Whether the chart lists songs or albums.")
    val kind: AppleChartKind,
    @FieldDoc("Time the chart was last updated, in epoch milliseconds.")
    val updatedAt: Long,
    @FieldDoc("The chart entries ordered by rank.")
    val entries: List<AppleChartEntry>,
)
