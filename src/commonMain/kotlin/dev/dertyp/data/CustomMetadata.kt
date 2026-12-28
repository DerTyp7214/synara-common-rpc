package dev.dertyp.data

import dev.dertyp.rpc.annotations.FieldDoc
import dev.dertyp.rpc.annotations.ModelDoc
import kotlinx.serialization.Serializable

@Serializable
@ModelDoc(
    "Manually provided metadata for custom audio uploads. Every field is optional; a field that is not given " +
        "leaves the tag of the uploaded file untouched.",
)
data class CustomMetadata(
    @FieldDoc("The title of the song.")
    val title: String? = null,
    @FieldDoc("Collection of artist names. Replaces the ARTIST and ARTISTS tags.")
    val artists: List<String>? = null,
    @FieldDoc("The name of the album.")
    val album: String? = null,
    @FieldDoc("The release year. Ignored when releaseDate is given.")
    val year: String? = null,
    @FieldDoc("The musical genre.")
    val genre: String? = null,
    @FieldDoc("The raw binary data of the cover image.")
    val coverData: ByteArray? = null,
    @FieldDoc("Collection of album artist names. Replaces the ALBUM_ARTIST and ALBUM_ARTISTS tags.")
    val albumArtists: List<String>? = null,
    @FieldDoc("The position of the track on its disc.")
    val trackNumber: Int? = null,
    @FieldDoc("The number of tracks on the disc.")
    val trackTotal: Int? = null,
    @FieldDoc("The number of the disc.")
    val discNumber: Int? = null,
    @FieldDoc("The number of discs of the release.")
    val discTotal: Int? = null,
    @FieldDoc("The release date as yyyy, yyyy-MM or yyyy-MM-dd. Written to the date tag in place of year.")
    val releaseDate: String? = null,
    @FieldDoc("The ISRC of the recording.")
    val isrc: String? = null,
    @FieldDoc("The barcode (UPC or EAN) of the release.")
    val barcode: String? = null,
    @FieldDoc("The MusicBrainz recording id, written as MUSICBRAINZ_TRACKID like Picard does.")
    val musicBrainzRecordingId: String? = null,
    @FieldDoc("The MusicBrainz release id, written as MUSICBRAINZ_ALBUMID.")
    val musicBrainzReleaseId: String? = null,
    @FieldDoc("The MusicBrainz release group id, written as MUSICBRAINZ_RELEASEGROUPID.")
    val musicBrainzReleaseGroupId: String? = null,
    @FieldDoc("The URL the track comes from, written as the URL tag.")
    val sourceUrl: String? = null,
    @FieldDoc("Whether the track is explicit, written as the ITUNESADVISORY, ADVISORY and EXPLICIT tags.")
    val explicit: Boolean? = null,
) {
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other == null || this::class != other::class) return false

        other as CustomMetadata

        if (title != other.title) return false
        if (artists != other.artists) return false
        if (album != other.album) return false
        if (year != other.year) return false
        if (genre != other.genre) return false
        if (coverData != null) {
            if (other.coverData == null) return false
            if (!coverData.contentEquals(other.coverData)) return false
        } else if (other.coverData != null) return false
        if (albumArtists != other.albumArtists) return false
        if (trackNumber != other.trackNumber) return false
        if (trackTotal != other.trackTotal) return false
        if (discNumber != other.discNumber) return false
        if (discTotal != other.discTotal) return false
        if (releaseDate != other.releaseDate) return false
        if (isrc != other.isrc) return false
        if (barcode != other.barcode) return false
        if (musicBrainzRecordingId != other.musicBrainzRecordingId) return false
        if (musicBrainzReleaseId != other.musicBrainzReleaseId) return false
        if (musicBrainzReleaseGroupId != other.musicBrainzReleaseGroupId) return false
        if (sourceUrl != other.sourceUrl) return false
        if (explicit != other.explicit) return false

        return true
    }

    override fun hashCode(): Int {
        var result = title?.hashCode() ?: 0
        result = 31 * result + (artists?.hashCode() ?: 0)
        result = 31 * result + (album?.hashCode() ?: 0)
        result = 31 * result + (year?.hashCode() ?: 0)
        result = 31 * result + (genre?.hashCode() ?: 0)
        result = 31 * result + (coverData?.contentHashCode() ?: 0)
        result = 31 * result + (albumArtists?.hashCode() ?: 0)
        result = 31 * result + (trackNumber ?: 0)
        result = 31 * result + (trackTotal ?: 0)
        result = 31 * result + (discNumber ?: 0)
        result = 31 * result + (discTotal ?: 0)
        result = 31 * result + (releaseDate?.hashCode() ?: 0)
        result = 31 * result + (isrc?.hashCode() ?: 0)
        result = 31 * result + (barcode?.hashCode() ?: 0)
        result = 31 * result + (musicBrainzRecordingId?.hashCode() ?: 0)
        result = 31 * result + (musicBrainzReleaseId?.hashCode() ?: 0)
        result = 31 * result + (musicBrainzReleaseGroupId?.hashCode() ?: 0)
        result = 31 * result + (sourceUrl?.hashCode() ?: 0)
        result = 31 * result + (explicit?.hashCode() ?: 0)
        return result
    }
}
