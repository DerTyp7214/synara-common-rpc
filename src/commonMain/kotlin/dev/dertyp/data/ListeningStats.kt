@file:UseContextualSerialization(PlatformUUID::class)

package dev.dertyp.data

import dev.dertyp.PlatformUUID
import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.UseContextualSerialization

@Serializable
@ModelDoc("A time range for listening statistics. DAY, WEEK, MONTH and YEAR run from the period start to now. LAST_WEEK, LAST_MONTH and LAST_YEAR cover the previous completed period.")
enum class StatsRange { DAY, WEEK, LAST_WEEK, MONTH, LAST_MONTH, YEAR, LAST_YEAR, ALL_TIME }

@Serializable
@ModelDoc("An explicit time period for listening statistics. Calendar periods follow the requested timezone.")
sealed class StatsPeriod {
    @Serializable
    @SerialName("Calendar")
    @ModelDoc("A calendar year, or a single month of it when month is set.")
    data class Calendar(
        @FieldDoc("The year, e.g. 2026.")
        val year: Int,
        @FieldDoc("The month from 1 (January) to 12 (December), or null for the whole year.")
        val month: Int? = null,
    ) : StatsPeriod()

    @Serializable
    @SerialName("Custom")
    @ModelDoc("A custom window between two points in time. It may span at most 20 years.")
    data class Custom(
        @FieldDoc("Start of the window (epoch milliseconds, inclusive).")
        val start: Long,
        @FieldDoc("End of the window (epoch milliseconds, exclusive). Must be after start.")
        val end: Long,
    ) : StatsPeriod()

    @Serializable
    @SerialName("AllTime")
    @ModelDoc("The full listen history up to now.")
    data object AllTime : StatsPeriod()
}

@Serializable
@ModelDoc("How top lists are ranked. LISTEN_COUNT ranks by deduplicated listen count. LISTENED_MS ranks by total milliseconds listened, which also surfaces entries whose plays were too short to count as listens.")
enum class TopOrder { LISTEN_COUNT, LISTENED_MS }

@Serializable
@ModelDoc("Comparison of the current range's listen count against the previous equivalent range.")
data class RangeComparison(
    @FieldDoc("Start of the previous range (epoch milliseconds, inclusive).")
    val previousStart: Long,
    @FieldDoc("End of the previous range (epoch milliseconds, exclusive).")
    val previousEnd: Long,
    @FieldDoc("Deduplicated listen count in the previous range.")
    val previousCount: Long,
    @FieldDoc("Percent change of the current count relative to the previous count, or null if the previous range had no listens.")
    val percentChange: Double?,
    @FieldDoc("Total milliseconds listened in the previous range.")
    val previousListenedMs: Long = 0,
)

@Serializable
@ModelDoc("A song ranked by listen count or time listened. Fallback entries for listens not matched to a library song carry a null songId.")
data class TopSongEntry(
    @FieldDoc("The library song, or null for listens not matched to the library.")
    val songId: PlatformUUID?,
    @FieldDoc("The song title.")
    val title: String,
    @FieldDoc("The artist name, or null if unknown.")
    val artistName: String?,
    @FieldDoc("The album name, or null if unknown.")
    val albumName: String?,
    @FieldDoc("The song's cover image, or null if none.")
    val coverId: PlatformUUID?,
    @FieldDoc("Deduplicated listen count in the range.")
    val listenCount: Long,
    @FieldDoc("The MusicBrainz recording MBID of an unmatched entry, or null.")
    val recordingMbid: PlatformUUID? = null,
    @FieldDoc("A representative ListenBrainz recording MSID of an unmatched entry, or null. When recordingMbid and recordingMsid are both null the entry cannot be linked.")
    val recordingMsid: PlatformUUID? = null,
    @FieldDoc("Total milliseconds listened to this song in the range, including plays too short to count as a listen.")
    val listenedMs: Long = 0,
    @FieldDoc("Time of the first counted listen of this song (epoch milliseconds). Set in discovery lists, null elsewhere.")
    val firstListenedAt: Long? = null,
    @FieldDoc("The library songs folded into this entry because they share an ISRC, each with its own counts, ordered by the requested metric. The entry itself shows the first of them with the summed counts. Empty when the entry stands for a single song.")
    val versions: List<TopSongEntry> = emptyList(),
)

@Serializable
@ModelDoc("An artist ranked by listen count or time listened. Fallback entries for listens not matched to a library artist carry a null artistId.")
data class TopArtistEntry(
    @FieldDoc("The library artist, or null for listens not matched to the library.")
    val artistId: PlatformUUID?,
    @FieldDoc("The artist name.")
    val name: String,
    @FieldDoc("The artist's image, or null if none.")
    val imageId: PlatformUUID?,
    @FieldDoc("Deduplicated listen count in the range.")
    val listenCount: Long,
    @FieldDoc("Total milliseconds listened to this artist in the range, including plays too short to count as a listen.")
    val listenedMs: Long = 0,
    @FieldDoc("Time of the first counted listen of this artist (epoch milliseconds). Set in discovery lists, null elsewhere.")
    val firstListenedAt: Long? = null,
)

@Serializable
@ModelDoc("An album ranked by listen count or time listened. Fallback entries for listens not matched to a library album carry a null albumId.")
data class TopAlbumEntry(
    @FieldDoc("The library album, or null for listens not matched to the library.")
    val albumId: PlatformUUID?,
    @FieldDoc("The album name.")
    val name: String,
    @FieldDoc("The album's cover image, or null if none.")
    val coverId: PlatformUUID?,
    @FieldDoc("Deduplicated listen count in the range.")
    val listenCount: Long,
    @FieldDoc("Total milliseconds listened to this album in the range, including plays too short to count as a listen.")
    val listenedMs: Long = 0,
    @FieldDoc("The album artist name, or null if unknown.")
    val artistName: String? = null,
    @FieldDoc("The primary library artist of the album, or null for albums not matched to the library.")
    val artistId: PlatformUUID? = null,
)

@Serializable
@ModelDoc("Distribution of listens over the hours of the day and days of the week, in the requested timezone.")
data class ListenClock(
    @FieldDoc("Listen counts per hour of day. 24 entries, index 0 = 00:00-00:59.")
    val hourOfDay: List<Long>,
    @FieldDoc("Listen counts per day of week. 7 entries, index 0 = Monday.")
    val dayOfWeek: List<Long>,
    @FieldDoc("Listen counts per day of week and hour of day. 7 lists of 24 entries, the outer index 0 = Monday, the inner index 0 = 00:00-00:59.")
    val weekHourGrid: List<List<Long>> = emptyList(),
)

@Serializable
@ModelDoc("Daily listening streaks in the requested timezone. The current and longest streaks cover the full listen history, the longest streak in range covers only runs that include a day of the requested range.")
data class ListeningStreaks(
    @FieldDoc("Consecutive days with at least one listen, ending today or yesterday.")
    val currentStreakDays: Int,
    @FieldDoc("Longest run of consecutive days with at least one listen over the full history.")
    val longestStreakDays: Int,
    @FieldDoc("Longest run of consecutive days with at least one listen that includes a day inside the requested range. Runs that start before or end after the range count with their full length.")
    val longestStreakInRangeDays: Int = 0,
)

@Serializable
@ModelDoc("Songs and artists listened to for the first time within the range.")
data class Discoveries(
    @FieldDoc("Songs first listened to within the range, ranked by the requested top order.")
    val songs: List<TopSongEntry>,
    @FieldDoc("Artists first listened to within the range, ranked by the requested top order.")
    val artists: List<TopArtistEntry>,
    @FieldDoc("Total number of artists first listened to within the range, independent of the list limit.")
    val discoveredArtistCount: Int = 0,
    @FieldDoc("Total number of songs first listened to within the range, independent of the list limit.")
    val discoveredSongCount: Int = 0,
)

@Serializable
@ModelDoc("Listening totals for one month of a calendar year.")
data class MonthStats(
    @FieldDoc("The month from 1 (January) to 12 (December).")
    val month: Int,
    @FieldDoc("Deduplicated listen count in the month.")
    val listenCount: Long,
    @FieldDoc("Total milliseconds listened in the month, including plays too short to count as a listen.")
    val listenedMs: Long,
    @FieldDoc("The most listened artist of the month, ranked by the requested top order, or null if the month has no listens.")
    val topArtist: TopArtistEntry?,
)

@Serializable
@ModelDoc("Listening totals for one day in the requested timezone.")
data class DayStats(
    @FieldDoc("The local date in ISO format (yyyy-MM-dd).")
    val date: String,
    @FieldDoc("Deduplicated listen count on the day.")
    val listenCount: Long,
    @FieldDoc("Total milliseconds listened on the day, including plays too short to count as a listen.")
    val listenedMs: Long,
)

@Serializable
@ModelDoc("Request to link a user's unmatched listens of a track to a library song, identified by recording MSID and/or MBID.")
data class LinkUnmatchedTrackRequest(
    @FieldDoc("The library song to link the listens to.")
    val songId: PlatformUUID,
    @FieldDoc("A ListenBrainz recording MSID of the unmatched track. The server expands it to the whole group.")
    val recordingMsid: PlatformUUID? = null,
    @FieldDoc("The MusicBrainz recording MBID of the unmatched track.")
    val recordingMbid: PlatformUUID? = null,
)

@Serializable
@ModelDoc("Result of linking unmatched listens to a library song.")
data class LinkUnmatchedTrackResult(
    @FieldDoc("Number of listens that were linked to the song.")
    val linkedListens: Int,
    @FieldDoc("Number of manual mappings accepted by the ListenBrainz API. 0 when the song has no recording MBID, no account token is stored, or no listens carry an MSID.")
    val submittedToListenBrainz: Int,
)

@Serializable
@ModelDoc("The kind of listens in a linked listen group. LOCAL groups hold plays on this server. LISTENBRAINZ groups hold listens imported from ListenBrainz.")
enum class ListenGroupSource { LOCAL, LISTENBRAINZ }

@Serializable
@ModelDoc("Identifies a group of listens linked to a library song. LOCAL groups are keyed by the song that was actually played. LISTENBRAINZ groups are keyed by recording MBID, or by recording MSID when there is no MBID. A LISTENBRAINZ key with neither holds the listens that carry no recording identity.")
data class LinkedListenGroupKey(
    @FieldDoc("The kind of listens in the group.")
    val source: ListenGroupSource,
    @FieldDoc("The library song that was actually played, for LOCAL groups. Null for LISTENBRAINZ groups.")
    val playedSongId: PlatformUUID? = null,
    @FieldDoc("The MusicBrainz recording MBID of a LISTENBRAINZ group, or null.")
    val recordingMbid: PlatformUUID? = null,
    @FieldDoc("The ListenBrainz recording MSID of a LISTENBRAINZ group without a recording MBID, or null.")
    val recordingMsid: PlatformUUID? = null,
)

@Serializable
@ModelDoc("A group of the user's listens that is linked to a library song.")
data class LinkedListenGroup(
    @FieldDoc("The key that identifies the group, to pass to relinkSong.")
    val key: LinkedListenGroupKey,
    @FieldDoc("The track name of the most recent listen in the group, or null if unknown.")
    val trackName: String? = null,
    @FieldDoc("The artist name of the most recent listen in the group, or null if unknown.")
    val artistName: String? = null,
    @FieldDoc("The release name of the most recent listen in the group, or null if unknown.")
    val releaseName: String? = null,
    @FieldDoc("Number of listens in the group.")
    val listenCount: Long,
    @FieldDoc("Total milliseconds listened across the group.")
    val listenedMs: Long,
    @FieldDoc("Time of the most recent listen in the group (epoch milliseconds).")
    val lastListenedAt: Long,
    @FieldDoc("True when the group was linked to the song by the user rather than automatically.")
    val linkedManually: Boolean,
)

@Serializable
@ModelDoc("A group of the user's listens of one track that is not linked to a library song. Listens are grouped by recording MBID, by recording MSID when there is no MBID, or by track and artist name when there is neither.")
data class UnmatchedListenGroup(
    @FieldDoc("The MusicBrainz recording MBID of the group, or null. When recordingMbid and recordingMsid are both null the group cannot be linked.")
    val recordingMbid: PlatformUUID? = null,
    @FieldDoc("The ListenBrainz recording MSID of the group, or null. For a group with a recording MBID this is the MSID of the most recent listen that has one.")
    val recordingMsid: PlatformUUID? = null,
    @FieldDoc("The track name of the most recent listen in the group, or null if unknown.")
    val trackName: String? = null,
    @FieldDoc("The artist name of the most recent listen in the group, or null if unknown.")
    val artistName: String? = null,
    @FieldDoc("The release name of the most recent listen in the group, or null if unknown.")
    val releaseName: String? = null,
    @FieldDoc("Number of listens in the group, including short plays.")
    val listenCount: Long,
    @FieldDoc("Total milliseconds listened across the group. Listens without a known played duration add 0.")
    val listenedMs: Long,
    @FieldDoc("Time of the most recent listen in the group (epoch milliseconds).")
    val lastListenedAt: Long,
)

@Serializable
@ModelDoc("Listening statistics for a time range over the user's unified listen history, deduplicated across local scrobbles and ListenBrainz imports.")
data class ListeningStats(
    @FieldDoc("The requested time range, or null when the statistics were requested for an explicit period.")
    val range: StatsRange?,
    @FieldDoc("The timezone used for range boundaries.")
    val timezone: String,
    @FieldDoc("Start of the range (epoch milliseconds, inclusive). 0 for ALL_TIME and the AllTime period.")
    val rangeStart: Long,
    @FieldDoc("End of the range (epoch milliseconds, exclusive). Now for open-ended ranges and the AllTime period, the period end for LAST_WEEK, LAST_MONTH, LAST_YEAR and the Calendar and Custom periods.")
    val rangeEnd: Long,
    @FieldDoc("Deduplicated listen count in the range. A play only counts when at least half of the song or at least 3 minutes were played. Plays without a known played duration always count.")
    val listenCount: Long,
    @FieldDoc("Total milliseconds listened in the range, including plays too short to count as a listen. Plays without a known played duration count the whole song duration.")
    val listenedMs: Long = 0,
    @FieldDoc("Comparison against the previous equivalent range, or null for ALL_TIME and the AllTime period. The previous range of a Calendar period is the previous month or year, the previous range of a Custom period is a window of the same length directly before it.")
    val comparison: RangeComparison?,
    @FieldDoc("Distinct songs listened to in the range.")
    val uniqueSongs: Int,
    @FieldDoc("Distinct artists listened to in the range.")
    val uniqueArtists: Int,
    @FieldDoc("Distinct albums listened to in the range.")
    val uniqueAlbums: Int,
    @FieldDoc("Most listened songs in the range, ranked by the requested top order.")
    val topSongs: List<TopSongEntry>,
    @FieldDoc("Most listened artists in the range, ranked by the requested top order.")
    val topArtists: List<TopArtistEntry>,
    @FieldDoc("Most listened albums in the range, ranked by the requested top order.")
    val topAlbums: List<TopAlbumEntry>,
    @FieldDoc("Hour-of-day and day-of-week listen distribution for the range.")
    val listenClock: ListenClock,
    @FieldDoc("Daily listening streaks. The current and longest streaks cover the full history, the longest streak in range covers only runs that include a day of the requested range.")
    val streaks: ListeningStreaks,
    @FieldDoc("Songs and artists first listened to within the range.")
    val discoveries: Discoveries,
    @FieldDoc("The requested period, or null when the statistics were requested for a named range.")
    val period: StatsPeriod? = null,
    @FieldDoc("Totals for each month of the year. 12 entries, only set for a calendar year period.")
    val months: List<MonthStats>? = null,
    @FieldDoc("Totals for each local day of the range including days without listens, in chronological order. Set for ranges of at most 366 days, null for longer ranges and the full history.")
    val days: List<DayStats>? = null,
)
