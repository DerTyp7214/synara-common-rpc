package dev.dertyp.services

import dev.dertyp.PlatformUUID
import dev.dertyp.data.LinkUnmatchedTrackRequest
import dev.dertyp.data.LinkUnmatchedTrackResult
import dev.dertyp.data.LinkedListenGroup
import dev.dertyp.data.LinkedListenGroupKey
import dev.dertyp.data.ListeningStats
import dev.dertyp.data.PaginatedResponse
import dev.dertyp.data.StatsPeriod
import dev.dertyp.data.StatsRange
import dev.dertyp.data.TopOrder
import dev.dertyp.data.UnmatchedListenGroup
import dev.dertyp.data.UserSong
import dev.dertyp.rpc.annotations.RestGet
import dev.dertyp.rpc.annotations.RestPost
import dev.dertyp.rpc.annotations.RpcDoc
import dev.dertyp.rpc.annotations.RpcParamDoc
import kotlinx.rpc.annotations.Rpc

@Rpc
@RpcDoc("Listening statistics over the current user's unified listen history (local scrobbles and ListenBrainz imports), deduplicated across sources.")
interface IListeningStatsService {
    @RestGet
    @RpcDoc("Compute listen count, previous-range comparison, top songs/artists/albums, listen clock, streaks, unique counts and new discoveries for a time range. Library songs sharing an ISRC are ranked and counted as one song entry.")
    suspend fun getStats(
        @RpcParamDoc("The time range to aggregate.") range: StatsRange,
        @RpcParamDoc("IANA timezone for range boundaries, e.g. Europe/Berlin. Invalid or blank falls back to UTC.") timezone: String,
        @RpcParamDoc("Maximum entries per top list. Clamped to 1..100.") topLimit: Int,
        @RpcParamDoc("Metric used to rank the top and discovery lists.") topOrder: TopOrder = TopOrder.LISTEN_COUNT,
    ): ListeningStats

    @RestGet
    @RpcDoc("Compute the same statistics as getStats for an explicit period: a calendar month or year, a custom window or the full history. Calendar years also return a monthly breakdown. Periods of at most 366 days also return daily totals. Library songs sharing an ISRC are ranked and counted as one song entry.")
    suspend fun getStatsForPeriod(
        @RpcParamDoc("The period to aggregate. Months must be 1..12, a custom window must end after it starts and span at most 20 years.") period: StatsPeriod,
        @RpcParamDoc("IANA timezone for period boundaries and daily totals, e.g. Europe/Berlin. Invalid or blank falls back to UTC.") timezone: String,
        @RpcParamDoc("Maximum entries per top list. Clamped to 1..100.") topLimit: Int,
        @RpcParamDoc("Metric used to rank the top and discovery lists and the monthly top artists.") topOrder: TopOrder = TopOrder.LISTEN_COUNT,
    ): ListeningStats

    @RestGet
    @RpcDoc("Return the current user's most played songs in a time range as a playable list, ranked by the given metric. Songs that are not in the library are left out. Library songs sharing an ISRC are ranked as one song by their summed counts and returned once, as the one ranked highest by the given metric.")
    suspend fun getTopSongs(
        @RpcParamDoc("The time range to aggregate.") range: StatsRange,
        @RpcParamDoc("IANA timezone for range boundaries, e.g. Europe/Berlin. Invalid or blank falls back to UTC.") timezone: String,
        @RpcParamDoc("Maximum number of songs. Clamped to 1..500.") limit: Int,
        @RpcParamDoc("Metric used to rank the songs.") order: TopOrder = TopOrder.LISTENED_MS,
    ): List<UserSong>

    @RestPost
    @RpcDoc("Link the current user's unmatched listens of a track to a library song, identified by recording MSID and/or MBID. The link persists, applies to future synced listens, and is submitted to ListenBrainz as a manual mapping when the song has a recording MBID.")
    suspend fun linkUnmatchedTrack(
        @RpcParamDoc("The unmatched track identity and the target library song.") request: LinkUnmatchedTrackRequest,
    ): LinkUnmatchedTrackResult

    @RestGet
    @RpcDoc("List the current user's listens that are not linked to a library song, grouped by track and ordered by listen count. A group with a recording MBID or MSID can be linked to a song with linkUnmatchedTrack.")
    suspend fun getUnmatchedListenGroups(
        @RpcParamDoc("The page index (starting from 0).") page: Int,
        @RpcParamDoc("Number of groups per page. Clamped to 1..500.") pageSize: Int,
    ): PaginatedResponse<UnmatchedListenGroup>

    @RestGet
    @RpcDoc("List the groups of the current user's listens that are linked to a library song. Each group can be moved to another song with relinkSong.")
    suspend fun getLinkedListenGroups(
        @RpcParamDoc("The library song.") songId: PlatformUUID,
    ): List<LinkedListenGroup>

    @RestPost
    @RpcDoc("Move the current user's listens from one library song to another, either all of them or only the given groups. The change persists for future listens of the moved groups, including local plays of the same song. It is submitted to ListenBrainz as a manual mapping when the target song has a recording MBID.")
    suspend fun relinkSong(
        @RpcParamDoc("The library song the listens are linked to now.") fromSongId: PlatformUUID,
        @RpcParamDoc("The library song to link the listens to.") toSongId: PlatformUUID,
        @RpcParamDoc("The groups to move, as returned by getLinkedListenGroups. Null moves every group.") groups: List<LinkedListenGroupKey>? = null,
    ): LinkUnmatchedTrackResult
}
