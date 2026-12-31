use serde::{Deserialize, Serialize};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use futures_util::Stream;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::sync::Arc;
use tokio::sync::mpsc;
use serde_bytes;

pub type FlowCallback = extern "C" fn(*mut c_void, *const u8, c_int);

#[repr(C)]
pub struct NativeRpcManager { _unused: [u8; 0] }

impl NativeRpcManager {
    pub fn new() -> *mut Self {
        unsafe { common_rpc_manager_create() }
    }
}

extern "C" {
    pub fn common_rpc_manager_create() -> *mut NativeRpcManager;
    pub fn common_rpc_manager_release(ptr: *mut NativeRpcManager);
    pub fn common_rpc_free_buffer(ptr: *mut u8);
    pub fn common_rpc_call(ptr: *mut NativeRpcManager, service: *const c_char, method: *const c_char, args: *const u8, len: c_int, out_len: *mut c_int) -> *mut u8;
    pub fn common_rpc_subscribe(ptr: *mut NativeRpcManager, service: *const c_char, method: *const c_char, args: *const u8, len: c_int, ctx: *mut c_void, cb: FlowCallback) -> *mut c_void;
    pub fn common_rpc_unsubscribe(job: *mut c_void);
    pub fn common_rpc_set_url(ptr: *mut NativeRpcManager, url: *const c_char);
    pub fn common_rpc_get_url(ptr: *mut NativeRpcManager) -> *mut c_char;
    pub fn common_rpc_validate_server(ptr: *mut NativeRpcManager, host: *const c_char, port: c_int, path: *const c_char, use_ssl: bool) -> c_int;
    pub fn common_rpc_update_auth(ptr: *mut NativeRpcManager, args: *const u8, len: c_int);
    pub fn common_rpc_is_authenticated(ptr: *mut NativeRpcManager) -> bool;
    pub fn common_rpc_get_auth_token(ptr: *mut NativeRpcManager) -> *mut c_char;
    pub fn common_rpc_get_refresh_token(ptr: *mut NativeRpcManager) -> *mut c_char;
    pub fn common_rpc_is_token_expired(ptr: *mut NativeRpcManager) -> bool;
}

pub struct ServerValidationResult {
    pub validated: bool,
    pub use_ssl: bool,
}

pub struct RpcStream<T> {
    rx: mpsc::UnboundedReceiver<T>,
    job: *mut c_void,
}

impl<T> RpcStream<T> {
    pub fn new(rx: mpsc::UnboundedReceiver<T>, job: *mut c_void) -> Self {
        Self { rx, job }
    }
}

impl<T> Stream for RpcStream<T> {
    type Item = T;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.rx.poll_recv(cx)
    }
}

impl<T> Drop for RpcStream<T> {
    fn drop(&mut self) {
        unsafe { common_rpc_unsubscribe(self.job) };
    }
}
unsafe impl<T> Send for RpcStream<T> {}

extern "C" fn flow_callback_handler<T: for<'de> Deserialize<'de> + Send + 'static>(ctx: *mut c_void, data: *const u8, len: c_int) {
    let tx = unsafe { &*(ctx as *const mpsc::UnboundedSender<T>) };
    let bytes = unsafe { std::slice::from_raw_parts(data, len as usize) };
    if let Ok(val) = serde_cbor::from_slice(bytes) {
        let _ = tx.send(val);
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)] #[serde(transparent)] pub struct PlatformUUID(pub serde_bytes::ByteBuf);
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)] #[serde(transparent)] pub struct PlatformDate(pub i64);
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)] #[serde(transparent)] pub struct PlatformDateTime(pub String);
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)] #[serde(transparent)] pub struct SuspendFunction0(pub serde_json::Value);

#[derive(Serialize, Deserialize, Debug, Clone)] pub struct RpcEnvelope { pub data: Option<serde_bytes::ByteBuf>, pub error: Option<String> }

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAlbumServiceByVersionGroupArgs {
    #[serde(rename = "versionGroupId")]
    pub version_group_id: PlatformUUID,
    pub explicit: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAlbumServiceByNameArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAlbumServiceRankedSearchArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub query: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAlbumServiceAllAlbumsArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub explicit: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAlbumServiceByColorArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub color: i32,
    pub range: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAlbumServiceSetMusicBrainzIdArgs {
    pub id: PlatformUUID,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAlbumServiceByArtistArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub singles: bool,
    pub explicit: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAnimatedImageServiceCreateAnimatedImageArgs {
    pub bytes: serde_bytes::ByteBuf,
    pub origin: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IApiKeyServiceCreateApiKeyArgs {
    pub label: String,
    pub scopes: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceRankedSearchArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub query: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceSetGroupArgs {
    pub id: PlatformUUID,
    #[serde(rename = "artistIds")]
    pub artist_ids: Option<Vec<PlatformUUID>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceByGroupArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "groupId")]
    pub group_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceAllArtistsArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceByColorArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub color: i32,
    pub range: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceCreateArtistArgs {
    pub name: String,
    #[serde(rename = "isGroup")]
    pub is_group: bool,
    pub about: String,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceSearchArtistOnMusicBrainzArgs {
    pub query: String,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceSetMusicBrainzIdArgs {
    pub id: PlatformUUID,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceSearchArtistImagesArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    pub query: String,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceSetArtistImageByUrlArgs {
    pub id: PlatformUUID,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceTopSongsArgs {
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub limit: i32,
    pub order: ArtistTopSongOrder,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceAddAliasArgs {
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IArtistServiceRemoveAliasArgs {
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IAuthServiceAuthenticateArgs {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IChartServiceAppleChartArgs {
    pub country: String,
    pub kind: AppleChartKind,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IClientRequestServiceCompleteArgs {
    #[serde(rename = "requestId")]
    pub request_id: PlatformUUID,
    pub status: ClientRequestStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IClientSettingsServiceGetSettingsArgs {
    pub scope: ClientSettingScope,
    pub device: Option<String>,
    #[serde(rename = "includeDeleted")]
    pub include_deleted: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IClientSettingsServiceGetChangesArgs {
    pub scope: ClientSettingScope,
    #[serde(rename = "sinceVersion")]
    pub since_version: i64,
    pub device: Option<String>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IClientSettingsServiceSetSettingsArgs {
    pub entries: Vec<ClientSettingWrite>,
    pub scope: ClientSettingScope,
    pub device: Option<String>,
    pub force: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IClientSettingsServiceGetHistoryArgs {
    pub scope: ClientSettingScope,
    pub key: String,
    pub device: Option<String>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IClientSettingsServiceRestoreArgs {
    pub scope: ClientSettingScope,
    pub key: String,
    pub version: i64,
    pub device: Option<String>,
    pub force: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IClientSettingsServiceRegisterDeviceArgs {
    #[serde(rename = "deviceId")]
    pub device_id: String,
    pub name: String,
    pub platform: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ICollectionServiceUpdateCollectionArgs {
    pub id: PlatformUUID,
    pub collection: InsertableCollection,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ICollectionServiceAddItemArgs {
    pub id: PlatformUUID,
    #[serde(rename = "itemType")]
    pub item_type: CollectionItemType,
    #[serde(rename = "itemId")]
    pub item_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ICollectionServiceRemoveItemArgs {
    pub id: PlatformUUID,
    #[serde(rename = "itemType")]
    pub item_type: CollectionItemType,
    #[serde(rename = "itemId")]
    pub item_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ICollectionServiceSetCollectionImageArgs {
    pub id: PlatformUUID,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ICollectionServiceRankedSearchArgs {
    #[serde(rename = "collectionId")]
    pub collection_id: PlatformUUID,
    pub query: String,
    pub explicit: bool,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ICoverGenerationServicePreviewCoverImageArgs {
    pub target: CoverTarget,
    pub params: CoverGenerationParams,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ICoverGenerationServiceApplyCoverArgs {
    pub target: CoverTarget,
    pub params: CoverGenerationParams,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ICustomAudioServiceUploadCustomAudioArgs {
    #[serde(rename = "fileData")]
    pub file_data: serde_bytes::ByteBuf,
    #[serde(rename = "fileName")]
    pub file_name: String,
    pub metadata: Option<CustomMetadata>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceCreateSongMosaicArgs {
    pub image: serde_bytes::ByteBuf,
    pub width: i32,
    pub height: i32,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub range: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceCreateAlbumMosaicArgs {
    pub image: serde_bytes::ByteBuf,
    pub width: i32,
    pub height: i32,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub range: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceGetSimilarSongsArgs {
    #[serde(rename = "seedSongIds")]
    pub seed_song_ids: Vec<PlatformUUID>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceGetSimilarSongsByPlaylistArgs {
    #[serde(rename = "playlistId")]
    pub playlist_id: PlatformUUID,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceGetSimilarSongsByBpmArgs {
    #[serde(rename = "seedSongIds")]
    pub seed_song_ids: Vec<PlatformUUID>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceGetSimilarSongsByEnergyArgs {
    #[serde(rename = "seedSongIds")]
    pub seed_song_ids: Vec<PlatformUUID>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceGetSimilarSongsByMoodArgs {
    #[serde(rename = "seedSongIds")]
    pub seed_song_ids: Vec<PlatformUUID>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceGetSongsBySameComposersArgs {
    #[serde(rename = "seedSongIds")]
    pub seed_song_ids: Vec<PlatformUUID>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceGetSongsBySameLyricistsArgs {
    #[serde(rename = "seedSongIds")]
    pub seed_song_ids: Vec<PlatformUUID>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IDiscoveryServiceGetSongsBySameProducersArgs {
    #[serde(rename = "seedSongIds")]
    pub seed_song_ids: Vec<PlatformUUID>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IEntityChangeServiceByArtistArgs {
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub since: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IEntityChangeServiceByAlbumArgs {
    #[serde(rename = "albumId")]
    pub album_id: PlatformUUID,
    pub since: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IEntityChangeServiceByPlaylistArgs {
    #[serde(rename = "playlistId")]
    pub playlist_id: PlatformUUID,
    pub since: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IEntityChangeServiceByCollectionArgs {
    #[serde(rename = "collectionId")]
    pub collection_id: PlatformUUID,
    pub since: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IEntityChangeServiceDeletedSinceArgs {
    #[serde(rename = "entityType")]
    pub entity_type: EntityType,
    pub since: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IFavSyncServiceInsertFavSyncArgs {
    pub service: SyncServiceType,
    #[serde(rename = "syncedAt")]
    pub synced_at: PlatformDate,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IFriendQuizServiceEstimateQuizArgs {
    #[serde(rename = "questionTypes")]
    pub question_types: Vec<QuizQuestionType>,
    #[serde(rename = "clipSeconds")]
    pub clip_seconds: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IHueServiceTestArgs {
    #[serde(rename = "bridgeId")]
    pub bridge_id: PlatformUUID,
    pub targets: Vec<HueTarget>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IImageServiceGetImageDataArgs {
    pub id: PlatformUUID,
    pub size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IImageServiceCreateImageArgs {
    pub bytes: serde_bytes::ByteBuf,
    pub origin: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IImageServiceMoveImagesArgs {
    #[serde(rename = "oldPath")]
    pub old_path: String,
    #[serde(rename = "newPath")]
    pub new_path: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IImageServiceGenerateMosaicImageArgs {
    pub image: serde_bytes::ByteBuf,
    pub width: i32,
    pub height: i32,
    #[serde(rename = "resultSize")]
    pub result_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IListenBackupServiceRestoreArgs {
    #[serde(rename = "sourceServerId")]
    pub source_server_id: Option<PlatformUUID>,
    #[serde(rename = "unknownUserTarget")]
    pub unknown_user_target: Option<PlatformUUID>,
    #[serde(rename = "adoptServerId")]
    pub adopt_server_id: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IListenBrainzServiceLinkArgs {
    pub username: String,
    pub token: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IListeningStatsServiceGetStatsArgs {
    pub range: StatsRange,
    pub timezone: String,
    #[serde(rename = "topLimit")]
    pub top_limit: i32,
    #[serde(rename = "topOrder")]
    pub top_order: TopOrder,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IListeningStatsServiceGetStatsForPeriodArgs {
    pub period: StatsPeriod,
    pub timezone: String,
    #[serde(rename = "topLimit")]
    pub top_limit: i32,
    #[serde(rename = "topOrder")]
    pub top_order: TopOrder,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IListeningStatsServiceGetTopSongsArgs {
    pub range: StatsRange,
    pub timezone: String,
    pub limit: i32,
    pub order: TopOrder,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IListeningStatsServiceGetUnmatchedListenGroupsArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IListeningStatsServiceRelinkSongArgs {
    #[serde(rename = "fromSongId")]
    pub from_song_id: PlatformUUID,
    #[serde(rename = "toSongId")]
    pub to_song_id: PlatformUUID,
    pub groups: Option<Vec<LinkedListenGroupKey>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsCandidateServiceGetLyricsArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "candidateId")]
    pub candidate_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsCandidateServiceFindLyricsArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    pub providers: Option<Vec<String>>,
    pub refresh: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsCandidateServiceFindLyricsByQueryArgs {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    #[serde(rename = "durationMs")]
    pub duration_ms: Option<i64>,
    pub providers: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsCandidateServiceGetLyricsCandidatesArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "includeContent")]
    pub include_content: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsCandidateServiceSetSyncedLyricsArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    pub lyrics: Option<SyncedLyrics>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsCandidateServiceImportSyncedLyricsArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    pub file: LyricsImport,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsCandidateServiceSetPreferredLyricsArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "candidateId")]
    pub candidate_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsCandidateServiceStreamLyricsArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    pub providers: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsSearchSearchLyricsArgs {
    pub artist: String,
    pub title: String,
    #[serde(rename = "syncedOnly")]
    pub synced_only: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILyricsServiceTranscribeLyricsArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    pub lyrics: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMirrorServiceGetSongDataArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    pub quality: i32,
    #[serde(rename = "chunkSize")]
    pub chunk_size: i32,
    pub force: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPlaybackServiceSetPlaybackStateArgs {
    #[serde(rename = "sessionId")]
    pub session_id: PlatformUUID,
    pub state: PlaybackState,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPlaylistServiceRankedSearchArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub query: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPlaylistServiceAllPlaylistsArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceBrowseShowsArgs {
    pub query: String,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceSearchIndexArgs {
    pub query: String,
    pub limit: i32,
    pub indexes: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceGetEpisodesArgs {
    #[serde(rename = "showId")]
    pub show_id: PlatformUUID,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "newestFirst")]
    pub newest_first: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceGetEpisodeWindowArgs {
    #[serde(rename = "episodeId")]
    pub episode_id: PlatformUUID,
    pub older: i32,
    pub newer: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceSearchEpisodesArgs {
    pub query: String,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceGetLatestEpisodesArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceGetInProgressArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceSetPlayedArgs {
    #[serde(rename = "episodeId")]
    pub episode_id: PlatformUUID,
    pub played: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceUpdateShowSettingsArgs {
    #[serde(rename = "showId")]
    pub show_id: PlatformUUID,
    pub settings: PodcastShowSettings,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IPodcastServiceStreamEpisodeArgs {
    #[serde(rename = "episodeId")]
    pub episode_id: PlatformUUID,
    pub offset: i64,
    #[serde(rename = "chunkSize")]
    pub chunk_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceGetQueueArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "includeSongs")]
    pub include_songs: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceBeginUploadArgs {
    #[serde(rename = "baseVersion")]
    pub base_version: i64,
    pub force: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceUploadPageArgs {
    #[serde(rename = "uploadId")]
    pub upload_id: PlatformUUID,
    pub items: Vec<QueueItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceCommitUploadArgs {
    #[serde(rename = "uploadId")]
    pub upload_id: PlatformUUID,
    pub meta: QueueMeta,
    #[serde(rename = "requestId")]
    pub request_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceInsertArgs {
    #[serde(rename = "baseVersion")]
    pub base_version: i64,
    pub position: i32,
    pub items: Vec<QueueItem>,
    pub force: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceRemoveArgs {
    #[serde(rename = "baseVersion")]
    pub base_version: i64,
    #[serde(rename = "queueIds")]
    pub queue_ids: Vec<i64>,
    pub force: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceMoveArgs {
    #[serde(rename = "baseVersion")]
    pub base_version: i64,
    #[serde(rename = "queueId")]
    pub queue_id: i64,
    #[serde(rename = "toPosition")]
    pub to_position: i32,
    pub force: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceSetCurrentIndexArgs {
    #[serde(rename = "baseVersion")]
    pub base_version: i64,
    #[serde(rename = "currentIndex")]
    pub current_index: i32,
    pub force: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceSetModesArgs {
    #[serde(rename = "baseVersion")]
    pub base_version: i64,
    #[serde(rename = "shuffleMode")]
    pub shuffle_mode: bool,
    #[serde(rename = "repeatMode")]
    pub repeat_mode: RepeatMode,
    pub force: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IQueueServiceSetSyncEnabledArgs {
    pub enabled: bool,
    #[serde(rename = "deviceName")]
    pub device_name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRadioChannelServiceRankedSearchArgs {
    #[serde(rename = "channelId")]
    pub channel_id: PlatformUUID,
    pub query: String,
    pub explicit: bool,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRadioChannelServiceUpdateChannelArgs {
    pub id: PlatformUUID,
    pub channel: InsertableRadioChannel,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRadioChannelServiceSetChannelImageArgs {
    pub id: PlatformUUID,
    pub bytes: serde_bytes::ByteBuf,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRadioChannelServiceAddChannelItemArgs {
    pub id: PlatformUUID,
    #[serde(rename = "type")]
    pub r#type: RadioChannelItemType,
    #[serde(rename = "itemId")]
    pub item_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRadioChannelServiceRemoveChannelItemArgs {
    pub id: PlatformUUID,
    #[serde(rename = "type")]
    pub r#type: RadioChannelItemType,
    #[serde(rename = "itemId")]
    pub item_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRadioServiceCreateRadioSessionArgs {
    #[serde(rename = "type")]
    pub r#type: RadioType,
    pub seed: Option<RadioSeed>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRecommendationServiceGetSimilarSongsArgs {
    #[serde(rename = "seedSongIds")]
    pub seed_song_ids: Vec<PlatformUUID>,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRecommendationServiceGetMixArgs {
    pub window: RecommendationWindow,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRecommendationServiceGetMoodPlaylistArgs {
    pub mood: String,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IReleaseServiceGetRecentReleasesArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IReleaseServiceGetArtistRecentReleasesArgs {
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "includeHidden")]
    pub include_hidden: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IReleaseServiceGetRecentReleasesByMusicBrainzIdArgs {
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: PlatformUUID,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IReleaseServiceGetReleaseImageArgs {
    #[serde(rename = "releaseId")]
    pub release_id: PlatformUUID,
    pub size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IReleaseServiceSetReleaseHiddenArgs {
    #[serde(rename = "releaseId")]
    pub release_id: PlatformUUID,
    pub hidden: bool,
    #[serde(rename = "includeRelated")]
    pub include_related: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRemoteControlServiceSendCommandArgs {
    #[serde(rename = "sessionId")]
    pub session_id: PlatformUUID,
    pub command: PlaybackCommand,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRemoteMirrorServiceGetRemoteImageDataArgs {
    pub config: RemoteServerConfig,
    #[serde(rename = "imageId")]
    pub image_id: PlatformUUID,
    pub size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRpcMetricsServiceLifetimeTotalsArgs {
    pub limit: i32,
    pub username: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IRpcMetricsServiceTimeSeriesArgs {
    pub service: String,
    pub method: String,
    #[serde(rename = "sinceMillis")]
    pub since_millis: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceSetLikeLevelArgs {
    pub id: PlatformUUID,
    pub level: LikeLevel,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceSetLyricsArgs {
    pub id: PlatformUUID,
    pub lyrics: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceSetArtistsArgs {
    pub id: PlatformUUID,
    #[serde(rename = "artistIds")]
    pub artist_ids: Vec<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceSetMusicBrainzIdArgs {
    pub id: PlatformUUID,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceByTitleArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub title: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceByArtistArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceLikedByArtistArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub explicit: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceByAlbumArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "albumId")]
    pub album_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceByPlaylistArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "playlistId")]
    pub playlist_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceByUserPlaylistArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "playlistId")]
    pub playlist_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceLikedSongsArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub explicit: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceSuperLikedSongsArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub explicit: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceAllSongsArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub explicit: bool,
    pub tags: Vec<SongTag>,
    #[serde(rename = "excludeTags")]
    pub exclude_tags: Vec<SongTag>,
    #[serde(rename = "titleTags")]
    pub title_tags: Vec<TitleTagKind>,
    #[serde(rename = "excludeTitleTags")]
    pub exclude_title_tags: Vec<TitleTagKind>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceByColorArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub color: i32,
    pub range: i32,
    pub explicit: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceRankedSearchArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub query: String,
    pub explicit: bool,
    pub liked: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceSearchByLyricsArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub query: String,
    pub explicit: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceStreamSongArgs {
    pub id: PlatformUUID,
    pub offset: i64,
    #[serde(rename = "chunkSize")]
    pub chunk_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceDownloadSongArgs {
    pub id: PlatformUUID,
    pub quality: i32,
    pub offset: i64,
    #[serde(rename = "chunkSize")]
    pub chunk_size: i32,
    pub force: bool,
    pub format: AudioFormat,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceStreamSongAtmosArgs {
    pub id: PlatformUUID,
    pub offset: i64,
    #[serde(rename = "chunkSize")]
    pub chunk_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceGetDownloadSizeArgs {
    pub id: PlatformUUID,
    pub quality: i32,
    pub force: bool,
    pub format: AudioFormat,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceGetDownloadSizesArgs {
    pub ids: Vec<PlatformUUID>,
    pub quality: i32,
    pub format: AudioFormat,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceAllSongIdsArgs {
    pub explicit: bool,
    pub tags: Vec<SongTag>,
    #[serde(rename = "excludeTags")]
    pub exclude_tags: Vec<SongTag>,
    #[serde(rename = "titleTags")]
    pub title_tags: Vec<TitleTagKind>,
    #[serde(rename = "excludeTitleTags")]
    pub exclude_title_tags: Vec<TitleTagKind>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ISongServiceMoveSongsArgs {
    #[serde(rename = "oldPath")]
    pub old_path: String,
    #[serde(rename = "newPath")]
    pub new_path: String,
    #[serde(rename = "originalIdPrefix")]
    pub original_id_prefix: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ITimecodeTagServiceCreateTagArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "tagType")]
    pub tag_type: TimecodeTagType,
    pub text: String,
    #[serde(rename = "timestampMs")]
    pub timestamp_ms: i64,
    #[serde(rename = "endMs")]
    pub end_ms: Option<i64>,
    pub action: TimecodeTagAction,
    pub fade: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ITimecodeTagServiceUpdateTagArgs {
    #[serde(rename = "tagId")]
    pub tag_id: PlatformUUID,
    #[serde(rename = "tagType")]
    pub tag_type: TimecodeTagType,
    pub text: String,
    #[serde(rename = "timestampMs")]
    pub timestamp_ms: i64,
    #[serde(rename = "endMs")]
    pub end_ms: Option<i64>,
    pub action: Option<TimecodeTagAction>,
    pub fade: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ITimecodeTagServiceReplaceTagsArgs {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    pub tags: Vec<TimecodeTagInput>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ITimecodeTagServiceListTagsArgs {
    #[serde(rename = "tagType")]
    pub tag_type: Option<TimecodeTagType>,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceListContributionsArgs {
    pub kind: Option<UiContributionKind>,
    pub slot: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceRenderSlotArgs {
    pub slot: String,
    pub context: UiContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceRenderArgs {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    pub context: UiContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceSubscribeArgs {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    #[serde(rename = "entityId")]
    pub entity_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceSubscribeLiveArgs {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    pub key: String,
    #[serde(rename = "entityId")]
    pub entity_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceSubscribeWithContextArgs {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    pub context: UiContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceSubscribeLiveWithContextArgs {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    pub key: String,
    pub context: UiContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceInvokeArgs {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    #[serde(rename = "actionId")]
    pub action_id: String,
    pub payload: UiInvokePayload,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceSearchArgs {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    pub key: String,
    pub query: String,
    pub context: UiContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceIntakeArgs {
    pub items: Vec<IntakeItem>,
    #[serde(rename = "resolverId")]
    pub resolver_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUiServiceSetHomeCardPinnedArgs {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    pub pinned: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceRankedSearchArgs {
    pub creator: Option<PlatformUUID>,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub query: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceAllPlaylistsArgs {
    pub creator: Option<PlatformUUID>,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceByColorArgs {
    pub creator: Option<PlatformUUID>,
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    pub color: i32,
    pub range: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceGetOrAddPlaylistArgs {
    #[serde(rename = "userId")]
    pub user_id: PlatformUUID,
    #[serde(rename = "customIdentifier")]
    pub custom_identifier: Option<String>,
    pub playlist: InsertablePlaylist,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceAddToPlaylistArgs {
    pub id: PlatformUUID,
    #[serde(rename = "songIds")]
    pub song_ids: Vec<(i64, PlatformUUID)>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceAddSongsToPlaylistArgs {
    pub id: PlatformUUID,
    #[serde(rename = "songIds")]
    pub song_ids: Vec<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceAddAlbumToPlaylistArgs {
    pub id: PlatformUUID,
    #[serde(rename = "albumId")]
    pub album_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceAddPlaylistToPlaylistArgs {
    pub id: PlatformUUID,
    #[serde(rename = "sourcePlaylistId")]
    pub source_playlist_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceAddUserPlaylistToPlaylistArgs {
    pub id: PlatformUUID,
    #[serde(rename = "sourcePlaylistId")]
    pub source_playlist_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceRemoveFromPlaylistArgs {
    pub id: PlatformUUID,
    #[serde(rename = "songIds")]
    pub song_ids: Vec<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceSetPlaylistImageArgs {
    pub id: PlatformUUID,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceCreatePlaylistFromArtistsArgs {
    #[serde(rename = "userId")]
    pub user_id: PlatformUUID,
    pub name: String,
    #[serde(rename = "artistIds")]
    pub artist_ids: Vec<PlatformUUID>,
    #[serde(rename = "maxSongsPerArtist")]
    pub max_songs_per_artist: i32,
    #[serde(rename = "sortStrategy")]
    pub sort_strategy: ArtistPlaylistSortStrategy,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceSetPublicArgs {
    pub id: PlatformUUID,
    #[serde(rename = "isPublic")]
    pub is_public: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceSetShareArgs {
    pub id: PlatformUUID,
    #[serde(rename = "userId")]
    pub user_id: PlatformUUID,
    pub access: PlaylistAccess,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceRemoveShareArgs {
    pub id: PlatformUUID,
    #[serde(rename = "userId")]
    pub user_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceSharedPlaylistsArgs {
    pub page: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserPlaylistServiceTransferOwnershipArgs {
    pub id: PlatformUUID,
    #[serde(rename = "newOwnerId")]
    pub new_owner_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserServiceSetCapabilitiesArgs {
    pub id: PlatformUUID,
    pub capabilities: Vec<UserCapability>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IUserServiceCreateUserArgs {
    pub user: AuthenticationRequest,
    #[serde(rename = "isAdmin")]
    pub is_admin: bool,
    pub capabilities: Vec<UserCapability>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IImportServiceImportIdsArgs {
    pub ids: Vec<PrefixedId>,
    #[serde(rename = "type")]
    pub r#type: Type,
    pub importer: Option<ImportBackend>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IImportServiceExistsByOriginalIdArgs {
    pub id: PrefixedId,
    #[serde(rename = "type")]
    pub r#type: Type,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IImportServiceSetImportCredentialsArgs {
    pub backend: ImportBackend,
    pub credentials: ImporterCredentials,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IImportServiceSearchArgs {
    pub query: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IImportServiceSearchAlbumsArgs {
    pub query: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ILinkResolverServiceResolvePlatformLinksArgs {
    pub urls: Vec<String>,
    pub isrc: Option<String>,
    pub upc: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceSearchArtistsArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    pub query: String,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceSearchArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    pub query: String,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceSearchAlbumsArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    pub query: String,
    pub limit: i32,
    #[serde(rename = "includeTracks")]
    pub include_tracks: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetAlbumIdByTrackIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "trackId")]
    pub track_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetImageUrlByAlbumIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "albumId")]
    pub album_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetArtistByMbIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "mbId")]
    pub mb_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetAlbumByMbIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "mbId")]
    pub mb_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetTrackByMbIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "mbId")]
    pub mb_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetImageUrlByArtistMbIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "mbId")]
    pub mb_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetImageUrlByAlbumMbIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "mbId")]
    pub mb_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetImageUrlByTrackMbIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "mbId")]
    pub mb_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetImageUrlsByAlbumIdsArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "albumIds")]
    pub album_ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetImageUrlByImageIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "imageId")]
    pub image_id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetTrackByIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "trackId")]
    pub track_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetTrackByIsrcArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    pub isrc: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetTracksByIdsArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "trackIds")]
    pub track_ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetAlbumsByIdsArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "albumIds")]
    pub album_ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetAlbumByBarcodeArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    pub barcode: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceAlbumExistsByIdArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "albumId")]
    pub album_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceGetArtistsByIdsArgs {
    #[serde(rename = "type")]
    pub r#type: MetadataType,
    #[serde(rename = "artistIds")]
    pub artist_ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMusicBrainzServiceSearchRecordingArgs {
    pub title: String,
    pub artists: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMusicBrainzServiceSearchReleaseArgs {
    pub title: String,
    pub artists: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMusicBrainzServiceSearchReleaseByBarcodeArgs {
    pub barcode: String,
    pub artists: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Album {
    pub id: PlatformUUID,
    pub name: String,
    pub artists: Vec<ArtistCredit>,
    #[serde(rename = "songCount")]
    pub song_count: i32,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<PlatformDateTime>,
    #[serde(rename = "totalDuration")]
    pub total_duration: i64,
    #[serde(rename = "totalSize")]
    pub total_size: i64,
    #[serde(rename = "coverId")]
    pub cover_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    pub genres: Vec<Genre>,
    #[serde(rename = "originalId")]
    pub original_id: Option<String>,
    pub barcode: Option<String>,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
    #[serde(rename = "animatedCoverId")]
    pub animated_cover_id: Option<PlatformUUID>,
    #[serde(rename = "animatedCoverImageId")]
    pub animated_cover_image_id: Option<PlatformUUID>,
    #[serde(rename = "animatedCoverBlurHash")]
    pub animated_cover_blur_hash: Option<String>,
    pub tags: Vec<TitleTag>,
    pub versions: Vec<Album>,
    #[serde(rename = "versionGroupId")]
    pub version_group_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ArtistCredit {
    pub id: PlatformUUID,
    pub name: String,
    #[serde(rename = "isGroup")]
    pub is_group: bool,
    pub artists: Vec<ArtistCredit>,
    pub genres: Vec<Genre>,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
    #[serde(rename = "isFollowed")]
    pub is_followed: bool,
    #[serde(rename = "creditedName")]
    pub credited_name: Option<String>,
    #[serde(rename = "joinPhrase")]
    pub join_phrase: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Genre {
    pub id: PlatformUUID,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TitleTag {
    pub kind: TitleTagKind,
    pub label: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum TitleTagKind {
    #[serde(rename = "FEAT")]
    Feat,
    #[serde(rename = "PROD")]
    Prod,
    #[serde(rename = "REMIX")]
    Remix,
    #[serde(rename = "MIX")]
    Mix,
    #[serde(rename = "LIVE")]
    Live,
    #[serde(rename = "COVER")]
    Cover,
    #[serde(rename = "ACOUSTIC")]
    Acoustic,
    #[serde(rename = "INSTRUMENTAL")]
    Instrumental,
    #[serde(rename = "EDIT")]
    Edit,
    #[serde(rename = "VERSION")]
    Version,
    #[serde(rename = "REMASTER")]
    Remaster,
    #[serde(rename = "DEMO")]
    Demo,
    #[serde(rename = "UNKNOWN")]
    Unknown,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub page: i32,
    pub total: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "hasNextPage")]
    pub has_next_page: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlbumExtendedMetadata {
    pub providers: Vec<ProviderEntry>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProviderEntry {
    pub provider: String,
    #[serde(rename = "externalId")]
    pub external_id: String,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    #[serde(rename = "rawUrl")]
    pub raw_url: String,
    #[serde(rename = "addedAt")]
    pub added_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AnimatedImage {
    pub id: PlatformUUID,
    pub path: String,
    #[serde(rename = "contentHash")]
    pub content_hash: String,
    pub origin: String,
    pub format: Option<String>,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsertableAnimatedImage {
    pub data: serde_bytes::ByteBuf,
    #[serde(rename = "contentHash")]
    pub content_hash: String,
    pub origin: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApiKeyScopeInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApiServicePermissions {
    pub service: String,
    #[serde(rename = "serviceScope")]
    pub service_scope: String,
    #[serde(rename = "readScope")]
    pub read_scope: Option<String>,
    pub methods: Vec<ApiMethodPermission>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApiMethodPermission {
    pub scope: String,
    pub function: String,
    #[serde(rename = "httpMethod")]
    pub http_method: String,
    pub path: String,
    #[serde(rename = "requiresAdmin")]
    pub requires_admin: bool,
    #[serde(rename = "requiredCapability")]
    pub required_capability: Option<UserCapability>,
    pub grantable: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum UserCapability {
    #[serde(rename = "IMPORT")]
    Import,
    #[serde(rename = "EDIT")]
    Edit,
    #[serde(rename = "DELETE")]
    Delete,
    #[serde(rename = "PODCAST_EDIT")]
    PodcastEdit,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApiKeyInfo {
    pub id: PlatformUUID,
    pub label: String,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    #[serde(rename = "lastUsed")]
    pub last_used: Option<i64>,
    #[serde(rename = "expiresAt")]
    pub expires_at: Option<i64>,
    #[serde(rename = "isRevoked")]
    pub is_revoked: bool,
    pub scopes: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Artist {
    pub id: PlatformUUID,
    pub name: String,
    #[serde(rename = "isGroup")]
    pub is_group: bool,
    pub artists: Vec<Artist>,
    pub about: String,
    pub genres: Vec<Genre>,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
    #[serde(rename = "isFollowed")]
    pub is_followed: bool,
    #[serde(rename = "creditedName")]
    pub credited_name: Option<String>,
    #[serde(rename = "joinPhrase")]
    pub join_phrase: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MergeArtists {
    pub name: String,
    pub image: Option<String>,
    #[serde(rename = "artistIds")]
    pub artist_ids: Vec<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SplitArtist {
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    #[serde(rename = "newArtists")]
    pub new_artists: std::collections::HashMap<String, Option<PlatformUUID>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzArtist {
    pub id: PlatformUUID,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub r#type: Option<ArtistType>,
    pub gender: Option<String>,
    pub country: Option<String>,
    #[serde(rename = "sortName")]
    pub sort_name: Option<String>,
    pub disambiguation: Option<String>,
    #[serde(rename = "lifeSpan")]
    pub life_span: Option<MusicBrainzLifeSpan>,
    pub area: Option<MusicBrainzArea>,
    #[serde(rename = "beginArea")]
    pub begin_area: Option<MusicBrainzArea>,
    #[serde(rename = "endArea")]
    pub end_area: Option<MusicBrainzArea>,
    pub tags: Option<Vec<MusicBrainzTag>>,
    pub genres: Option<Vec<MusicBrainzGenre>>,
    pub aliases: Option<Vec<MusicBrainzAlias>>,
    pub relations: Option<Vec<MusicBrainzRelation>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ArtistType {
    #[serde(rename = "PERSON")]
    Person,
    #[serde(rename = "GROUP")]
    Group,
    #[serde(rename = "ORCHESTRA")]
    Orchestra,
    #[serde(rename = "CHOIR")]
    Choir,
    #[serde(rename = "CHARACTER")]
    Character,
    #[serde(rename = "OTHER")]
    Other,
    #[serde(rename = "UNKNOWN")]
    Unknown,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzLifeSpan {
    pub begin: Option<String>,
    pub end: Option<String>,
    pub ended: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzArea {
    pub id: PlatformUUID,
    pub name: Option<String>,
    #[serde(rename = "sortName")]
    pub sort_name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzTag {
    pub count: i32,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzGenre {
    pub id: PlatformUUID,
    pub name: String,
    pub count: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzAlias {
    pub name: String,
    #[serde(rename = "sortName")]
    pub sort_name: String,
    pub locale: Option<String>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub primary: Option<bool>,
    #[serde(rename = "beginDate")]
    pub begin_date: Option<String>,
    #[serde(rename = "endDate")]
    pub end_date: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzRelation {
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub url: Option<MusicBrainzRelationUrl>,
    #[serde(rename = "releaseGroup")]
    pub release_group: Option<MusicBrainzReleaseGroup>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzRelationUrl {
    pub id: PlatformUUID,
    pub resource: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzReleaseGroup {
    pub id: PlatformUUID,
    pub title: String,
    #[serde(rename = "primaryType")]
    pub primary_type: Option<String>,
    #[serde(rename = "firstReleaseDate")]
    pub first_release_date: Option<String>,
    pub relations: Option<Vec<MusicBrainzRelation>>,
    pub tags: Option<Vec<MusicBrainzTag>>,
    pub genres: Option<Vec<MusicBrainzGenre>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MetadataType {
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceImage {
    pub url: String,
    pub width: i32,
    pub height: i32,
    pub animated: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ArtistTopSongOrder {
    #[serde(rename = "GLOBAL_LISTENS")]
    GlobalListens,
    #[serde(rename = "OWN_LISTENS")]
    OwnListens,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ArtistTopSong {
    pub song: UserSong,
    #[serde(rename = "globalListenCount")]
    pub global_listen_count: Option<i64>,
    #[serde(rename = "globalUserCount")]
    pub global_user_count: Option<i64>,
    #[serde(rename = "ownListenCount")]
    pub own_listen_count: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserSong {
    pub id: PlatformUUID,
    pub title: String,
    pub artists: Vec<ArtistCredit>,
    pub album: Option<Album>,
    pub duration: i64,
    pub explicit: bool,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<PlatformDateTime>,
    pub path: String,
    #[serde(rename = "originalUrl")]
    pub original_url: String,
    #[serde(rename = "trackNumber")]
    pub track_number: i32,
    #[serde(rename = "discNumber")]
    pub disc_number: i32,
    pub copyright: String,
    pub audio: Option<AudioInfo>,
    pub atmos: Option<AudioInfo>,
    #[serde(rename = "coverId")]
    pub cover_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
    pub isrc: Option<String>,
    pub genres: Vec<Genre>,
    #[serde(rename = "animatedCoverId")]
    pub animated_cover_id: Option<PlatformUUID>,
    #[serde(rename = "animatedCoverImageId")]
    pub animated_cover_image_id: Option<PlatformUUID>,
    #[serde(rename = "animatedCoverBlurHash")]
    pub animated_cover_blur_hash: Option<String>,
    #[serde(rename = "audioStartMs")]
    pub audio_start_ms: Option<i64>,
    pub tags: Vec<TitleTag>,
    #[serde(rename = "lyricsInfo")]
    pub lyrics_info: Option<SongLyricsInfo>,
    #[serde(rename = "isFavourite")]
    pub is_favourite: Option<bool>,
    #[serde(rename = "userSongCreatedAt")]
    pub user_song_created_at: Option<PlatformDate>,
    #[serde(rename = "userSongUpdatedAt")]
    pub user_song_updated_at: Option<PlatformDate>,
    #[serde(rename = "likeLevel")]
    pub like_level: Option<LikeLevel>,
    #[serde(rename = "superLikedAt")]
    pub super_liked_at: Option<PlatformDate>,
    #[serde(rename = "playbackTags")]
    pub playback_tags: Vec<TimecodeTag>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AudioInfo {
    pub codec: String,
    #[serde(rename = "sampleRate")]
    pub sample_rate: i32,
    #[serde(rename = "bitsPerSample")]
    pub bits_per_sample: i32,
    #[serde(rename = "bitRate")]
    pub bit_rate: i64,
    #[serde(rename = "fileSize")]
    pub file_size: i64,
    pub channels: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SongLyricsInfo {
    pub available: bool,
    #[serde(rename = "syncLevel")]
    pub sync_level: Option<LyricsSyncLevel>,
    pub levels: Vec<LyricsSyncLevel>,
    pub instrumental: bool,
    #[serde(rename = "defaultCandidateId")]
    pub default_candidate_id: Option<PlatformUUID>,
    #[serde(rename = "defaultProvider")]
    pub default_provider: Option<String>,
    #[serde(rename = "candidateCount")]
    pub candidate_count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum LyricsSyncLevel {
    #[serde(rename = "PLAIN")]
    Plain,
    #[serde(rename = "LINE")]
    Line,
    #[serde(rename = "WORD")]
    Word,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum LikeLevel {
    #[serde(rename = "NONE")]
    None,
    #[serde(rename = "LIKE")]
    Like,
    #[serde(rename = "SUPER")]
    Super,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TimecodeTag {
    pub id: PlatformUUID,
    #[serde(rename = "userId")]
    pub user_id: PlatformUUID,
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "type")]
    pub r#type: TimecodeTagType,
    pub text: String,
    #[serde(rename = "timestampMs")]
    pub timestamp_ms: i64,
    #[serde(rename = "endMs")]
    pub end_ms: Option<i64>,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
    pub action: TimecodeTagAction,
    pub fade: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum TimecodeTagType {
    #[serde(rename = "CHAPTER")]
    Chapter,
    #[serde(rename = "MARKER")]
    Marker,
    #[serde(rename = "NOTE")]
    Note,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum TimecodeTagAction {
    #[serde(rename = "NONE")]
    None,
    #[serde(rename = "PLAY_ONLY")]
    PlayOnly,
    #[serde(rename = "SKIP")]
    Skip,
    #[serde(rename = "SKIP_TO")]
    SkipTo,
    #[serde(rename = "PLAY_UNTIL")]
    PlayUntil,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ArtistAlias {
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SongAudioData {
    pub bpm: Option<Double>,
    pub key: Option<String>,
    pub scale: Option<AudioScale>,
    pub loudness: Option<Double>,
    pub energy: Option<Double>,
    pub valence: Option<Double>,
    pub danceability: Option<Double>,
    pub acousticness: Option<Double>,
    pub instrumentalness: Option<Double>,
    pub speechiness: Option<Double>,
    pub composer: Option<Vec<String>>,
    pub lyricist: Option<Vec<String>>,
    pub producers: Option<Vec<String>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum AudioScale {
    Major,
    Minor,
    MajMin,
    Unknown,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SongAudioTimeline {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "beatsMs")]
    pub beats_ms: Vec<i32>,
    #[serde(rename = "beatsCount")]
    pub beats_count: Option<i32>,
    #[serde(rename = "onsetRate")]
    pub onset_rate: Option<Double>,
    #[serde(rename = "envelopeHz")]
    pub envelope_hz: i32,
    #[serde(rename = "envelopeDb")]
    pub envelope_db: Vec<Float>,
    #[serde(rename = "bassEnvelopeDb")]
    pub bass_envelope_db: Vec<Float>,
    #[serde(rename = "bandHz")]
    pub band_hz: i32,
    pub bands: Vec<SongAudioBand>,
    #[serde(rename = "loudnessRange")]
    pub loudness_range: Option<Double>,
    #[serde(rename = "dynamicComplexity")]
    pub dynamic_complexity: Option<Double>,
    pub source: String,
    pub version: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SongAudioBand {
    pub band: AudioBand,
    #[serde(rename = "lowHz")]
    pub low_hz: i32,
    #[serde(rename = "highHz")]
    pub high_hz: i32,
    #[serde(rename = "levelsDb")]
    pub levels_db: Vec<Float>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum AudioBand {
    #[serde(rename = "SUB")]
    Sub,
    #[serde(rename = "KICK")]
    Kick,
    #[serde(rename = "LOW_MID")]
    LowMid,
    #[serde(rename = "MID")]
    Mid,
    #[serde(rename = "HIGH")]
    High,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthenticationResponse {
    pub token: String,
    #[serde(rename = "refreshToken")]
    pub refresh_token: String,
    #[serde(rename = "expiresAt")]
    pub expires_at: PlatformDate,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoginOptions {
    #[serde(rename = "passwordLogin")]
    pub password_login: PasswordLogin,
    pub oidc: Option<OidcOption>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum PasswordLogin {
    #[serde(rename = "EVERYONE")]
    Everyone,
    #[serde(rename = "ADMINS")]
    Admins,
    #[serde(rename = "OFF")]
    Off,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OidcOption {
    pub label: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OidcLoginRequest {
    #[serde(rename = "redirectUri")]
    pub redirect_uri: String,
    #[serde(rename = "codeChallenge")]
    pub code_challenge: String,
    pub state: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OidcLoginStart {
    #[serde(rename = "authorizationUrl")]
    pub authorization_url: String,
    #[serde(rename = "expiresAt")]
    pub expires_at: PlatformDate,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OidcLoginCompletion {
    pub code: String,
    #[serde(rename = "codeVerifier")]
    pub code_verifier: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackupInfo {
    pub name: String,
    pub size: i64,
    pub date: i64,
    #[serde(rename = "serverVersion")]
    pub server_version: Option<String>,
    #[serde(rename = "commitHash")]
    pub commit_hash: Option<String>,
    #[serde(rename = "buildTime")]
    pub build_time: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackupResult {
    #[serde(rename = "fileName")]
    pub file_name: String,
    pub size: i64,
    #[serde(rename = "imageCount")]
    pub image_count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Change {
    pub topic: ChangeTopic,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ChangeTopic {
    #[serde(rename = "UNKNOWN")]
    Unknown,
    #[serde(rename = "ONLINE_DEVICES")]
    OnlineDevices,
    #[serde(rename = "HOME_CARDS")]
    HomeCards,
    #[serde(rename = "LISTENS")]
    Listens,
    #[serde(rename = "LISTENBRAINZ_STATUS")]
    ListenbrainzStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum AppleChartKind {
    #[serde(rename = "SONGS")]
    Songs,
    #[serde(rename = "ALBUMS")]
    Albums,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppleChart {
    pub country: String,
    pub kind: AppleChartKind,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
    pub entries: Vec<AppleChartEntry>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppleChartEntry {
    pub rank: i32,
    #[serde(rename = "appleId")]
    pub apple_id: String,
    pub name: String,
    #[serde(rename = "artistName")]
    pub artist_name: String,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<String>,
    #[serde(rename = "artworkUrl")]
    pub artwork_url: Option<String>,
    pub url: String,
    pub genres: Vec<String>,
    pub song: Option<UserSong>,
    pub album: Option<Album>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientRequest {
    pub id: PlatformUUID,
    #[serde(rename = "requestedAt")]
    pub requested_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientDescription {
    #[serde(rename = "deviceName")]
    pub device_name: String,
    pub platform: String,
    #[serde(rename = "deviceId")]
    pub device_id: Option<String>,
    pub capabilities: Vec<ClientCapability>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ClientCapability {
    #[serde(rename = "QUEUE_SYNC")]
    QueueSync,
    #[serde(rename = "REMOTE_CONTROL")]
    RemoteControl,
    #[serde(rename = "REMOTE_VOLUME")]
    RemoteVolume,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ClientRequestStatus {
    #[serde(rename = "COMPLETED")]
    Completed,
    #[serde(rename = "REJECTED")]
    Rejected,
    #[serde(rename = "TIMED_OUT")]
    TimedOut,
    #[serde(rename = "UNREACHABLE")]
    Unreachable,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OnlineDevice {
    #[serde(rename = "sessionId")]
    pub session_id: PlatformUUID,
    #[serde(rename = "deviceName")]
    pub device_name: String,
    pub platform: String,
    #[serde(rename = "deviceId")]
    pub device_id: Option<String>,
    pub capabilities: Vec<ClientCapability>,
    #[serde(rename = "isCurrent")]
    pub is_current: bool,
    #[serde(rename = "connectedAt")]
    pub connected_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ClientSettingScope {
    #[serde(rename = "SYNCED")]
    Synced,
    #[serde(rename = "DEVICE")]
    Device,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientSetting {
    pub key: String,
    pub value: Option<String>,
    pub deleted: bool,
    pub version: i64,
    #[serde(rename = "modifiedAt")]
    pub modified_at: i64,
    #[serde(rename = "modifiedByDeviceId")]
    pub modified_by_device_id: Option<String>,
    pub scope: ClientSettingScope,
    #[serde(rename = "deviceId")]
    pub device_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientSettingsSnapshot {
    #[serde(rename = "deviceId")]
    pub device_id: String,
    #[serde(rename = "syncedVersion")]
    pub synced_version: i64,
    #[serde(rename = "deviceVersion")]
    pub device_version: i64,
    pub entries: Vec<ClientSetting>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientSettingsChanges {
    pub scope: ClientSettingScope,
    #[serde(rename = "deviceId")]
    pub device_id: Option<String>,
    pub version: i64,
    pub entries: Vec<ClientSetting>,
    #[serde(rename = "hasMore")]
    pub has_more: bool,
    #[serde(rename = "fullResync")]
    pub full_resync: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientSettingWrite {
    pub key: String,
    pub value: Option<String>,
    #[serde(rename = "baseVersion")]
    pub base_version: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientSettingsWriteResult {
    pub version: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientSettingsChange {
    pub scope: ClientSettingScope,
    #[serde(rename = "deviceId")]
    pub device_id: Option<String>,
    pub version: i64,
    pub keys: Vec<String>,
    #[serde(rename = "modifiedByDeviceId")]
    pub modified_by_device_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClientDevice {
    #[serde(rename = "deviceId")]
    pub device_id: String,
    pub name: String,
    pub platform: String,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    #[serde(rename = "lastSeenAt")]
    pub last_seen_at: i64,
    #[serde(rename = "settingsVersion")]
    pub settings_version: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MediaCollection {
    pub id: PlatformUUID,
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    pub creator: PlatformUUID,
    #[serde(rename = "totalSizeBytes")]
    pub total_size_bytes: i64,
    #[serde(rename = "songCount")]
    pub song_count: i32,
    #[serde(rename = "songItemCount")]
    pub song_item_count: i32,
    #[serde(rename = "albumCount")]
    pub album_count: i32,
    #[serde(rename = "artistCount")]
    pub artist_count: i32,
    #[serde(rename = "playlistCount")]
    pub playlist_count: i32,
    #[serde(rename = "imageSource")]
    pub image_source: Option<ImageSource>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ImageSource {
    #[serde(rename = "USER")]
    User,
    #[serde(rename = "GENERATED")]
    Generated,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsertableCollection {
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum CollectionItemType {
    #[serde(rename = "SONG")]
    Song,
    #[serde(rename = "ALBUM")]
    Album,
    #[serde(rename = "ARTIST")]
    Artist,
    #[serde(rename = "PLAYLIST")]
    Playlist,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CollectionSearchResults {
    pub songs: PaginatedResponse<CollectionSongMatch>,
    pub artists: PaginatedResponse<Artist>,
    pub albums: PaginatedResponse<Album>,
    pub playlists: PaginatedResponse<UserPlaylist>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CollectionSongMatch {
    pub song: UserSong,
    #[serde(rename = "directMember")]
    pub direct_member: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserPlaylist {
    pub id: PlatformUUID,
    pub name: String,
    pub songs: Vec<PlatformUUID>,
    #[serde(rename = "songEntries")]
    pub song_entries: Option<Vec<UserPlaylistSong>>,
    #[serde(rename = "totalDuration")]
    pub total_duration: i64,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    pub creator: PlatformUUID,
    pub description: String,
    pub origin: Option<String>,
    #[serde(rename = "modifiedAt")]
    pub modified_at: Option<PlatformDate>,
    #[serde(rename = "imageSource")]
    pub image_source: Option<ImageSource>,
    #[serde(rename = "isPublic")]
    pub is_public: bool,
    pub shares: Vec<PlaylistShare>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserPlaylistSong {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "addedAt")]
    pub added_at: i64,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaylistShare {
    #[serde(rename = "userId")]
    pub user_id: PlatformUUID,
    pub access: PlaylistAccess,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum PlaylistAccess {
    #[serde(rename = "READ")]
    Read,
    #[serde(rename = "WRITE")]
    Write,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoverGenerationOptions {
    pub styles: Vec<CoverStyle>,
    pub packs: Vec<CoverPackInfo>,
    #[serde(rename = "nsfwEnabled")]
    pub nsfw_enabled: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum CoverStyle {
    #[serde(rename = "AUTO")]
    Auto,
    #[serde(rename = "SINGLE")]
    Single,
    #[serde(rename = "GRID")]
    Grid,
    #[serde(rename = "MOSAIC")]
    Mosaic,
    #[serde(rename = "STACKED")]
    Stacked,
    #[serde(rename = "GRADIENT")]
    Gradient,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoverPackInfo {
    pub id: String,
    pub name: String,
    pub tags: Vec<String>,
    pub nsfw: bool,
    pub attribution: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoverTarget {
    #[serde(rename = "type")]
    pub r#type: CoverTargetType,
    pub id: PlatformUUID,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum CoverTargetType {
    #[serde(rename = "PLAYLIST")]
    Playlist,
    #[serde(rename = "COLLECTION")]
    Collection,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoverInfo {
    pub target: CoverTarget,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    pub source: Option<ImageSource>,
    pub style: Option<CoverStyle>,
    pub seed: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CoverGenerationParams {
    pub style: CoverStyle,
    pub seed: Option<i64>,
    #[serde(rename = "allowNsfw")]
    pub allow_nsfw: bool,
    #[serde(rename = "includeTitle")]
    pub include_title: bool,
    pub pack: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CustomMetadata {
    pub title: Option<String>,
    pub artists: Option<Vec<String>>,
    pub album: Option<String>,
    pub year: Option<String>,
    pub genre: Option<String>,
    #[serde(rename = "coverData")]
    pub cover_data: Option<serde_bytes::ByteBuf>,
    #[serde(rename = "albumArtists")]
    pub album_artists: Option<Vec<String>>,
    #[serde(rename = "trackNumber")]
    pub track_number: Option<i32>,
    #[serde(rename = "trackTotal")]
    pub track_total: Option<i32>,
    #[serde(rename = "discNumber")]
    pub disc_number: Option<i32>,
    #[serde(rename = "discTotal")]
    pub disc_total: Option<i32>,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<String>,
    pub isrc: Option<String>,
    pub barcode: Option<String>,
    #[serde(rename = "musicBrainzRecordingId")]
    pub music_brainz_recording_id: Option<String>,
    #[serde(rename = "musicBrainzReleaseId")]
    pub music_brainz_release_id: Option<String>,
    #[serde(rename = "musicBrainzReleaseGroupId")]
    pub music_brainz_release_group_id: Option<String>,
    #[serde(rename = "sourceUrl")]
    pub source_url: Option<String>,
    pub explicit: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EntityChangeWindow {
    #[serde(rename = "serverTime")]
    pub server_time: i64,
    #[serde(rename = "availableSince")]
    pub available_since: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EntityChange {
    #[serde(rename = "entityType")]
    pub entity_type: EntityType,
    #[serde(rename = "entityId")]
    pub entity_id: PlatformUUID,
    pub aspect: EntityChangeAspect,
    pub kind: EntityChangeKind,
    #[serde(rename = "changedAt")]
    pub changed_at: i64,
    #[serde(rename = "replacedBy")]
    pub replaced_by: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum EntityType {
    #[serde(rename = "UNKNOWN")]
    Unknown,
    #[serde(rename = "SONG")]
    Song,
    #[serde(rename = "ALBUM")]
    Album,
    #[serde(rename = "ARTIST")]
    Artist,
    #[serde(rename = "USER_PLAYLIST")]
    UserPlaylist,
    #[serde(rename = "PLAYLIST")]
    Playlist,
    #[serde(rename = "COLLECTION")]
    Collection,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum EntityChangeAspect {
    #[serde(rename = "UNKNOWN")]
    Unknown,
    #[serde(rename = "DATA")]
    Data,
    #[serde(rename = "MEMBERS")]
    Members,
    #[serde(rename = "LIKE")]
    Like,
    #[serde(rename = "TIMECODES")]
    Timecodes,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum EntityChangeKind {
    #[serde(rename = "UNKNOWN")]
    Unknown,
    #[serde(rename = "CREATED")]
    Created,
    #[serde(rename = "UPDATED")]
    Updated,
    #[serde(rename = "DELETED")]
    Deleted,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum SyncServiceType {
    #[serde(rename = "tidal")]
    Tidal,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FavSync {
    #[serde(rename = "userId")]
    pub user_id: PlatformUUID,
    pub service: SyncServiceType,
    #[serde(rename = "syncedAt")]
    pub synced_at: PlatformDate,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizAvailability {
    pub status: QuizAvailabilityStatus,
    #[serde(rename = "activeCount")]
    pub active_count: i32,
    #[serde(rename = "maxActive")]
    pub max_active: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum QuizAvailabilityStatus {
    #[serde(rename = "AVAILABLE")]
    Available,
    #[serde(rename = "DISABLED")]
    Disabled,
    #[serde(rename = "NO_PROXY")]
    NoProxy,
    #[serde(rename = "PROXY_NOT_TLS")]
    ProxyNotTls,
    #[serde(rename = "LIMIT_REACHED")]
    LimitReached,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum QuizQuestionType {
    #[serde(rename = "TOP_ARTIST")]
    TopArtist,
    #[serde(rename = "SONG_OF_PERIOD")]
    SongOfPeriod,
    #[serde(rename = "NAME_THAT_SONG")]
    NameThatSong,
    #[serde(rename = "PLAYED_MORE")]
    PlayedMore,
    #[serde(rename = "LISTEN_TIME_OF_DAY")]
    ListenTimeOfDay,
    #[serde(rename = "BIGGEST_DISCOVERY")]
    BiggestDiscovery,
    #[serde(rename = "MINUTES_LISTENED")]
    MinutesListened,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizEstimate {
    #[serde(rename = "questionCount")]
    pub question_count: i32,
    pub bytes: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateQuizRequest {
    pub title: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub period: StatsPeriod,
    pub timezone: String,
    #[serde(rename = "questionTypes")]
    pub question_types: Vec<QuizQuestionType>,
    #[serde(rename = "clipSeconds")]
    pub clip_seconds: i32,
    #[serde(rename = "expiryDays")]
    pub expiry_days: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatsPeriod {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizBuildProgress {
    pub step: QuizBuildStep,
    pub current: i32,
    pub total: i32,
    pub link: Option<QuizLink>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum QuizBuildStep {
    #[serde(rename = "PICKING_QUESTIONS")]
    PickingQuestions,
    #[serde(rename = "CUTTING_CLIPS")]
    CuttingClips,
    #[serde(rename = "ENCRYPTING")]
    Encrypting,
    #[serde(rename = "SAVED")]
    Saved,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizLink {
    pub url: String,
    #[serde(rename = "proxyHost")]
    pub proxy_host: String,
    #[serde(rename = "proxyPort")]
    pub proxy_port: i32,
    pub tls: bool,
    #[serde(rename = "instanceId")]
    pub instance_id: String,
    #[serde(rename = "quizId")]
    pub quiz_id: String,
    pub key: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizSummary {
    pub id: String,
    pub title: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    #[serde(rename = "expiresAt")]
    pub expires_at: i64,
    #[serde(rename = "endedAt")]
    pub ended_at: Option<i64>,
    pub status: QuizStatus,
    #[serde(rename = "questionCount")]
    pub question_count: i32,
    #[serde(rename = "clipSeconds")]
    pub clip_seconds: i32,
    #[serde(rename = "playedCount")]
    pub played_count: i32,
    #[serde(rename = "topScore")]
    pub top_score: Option<i32>,
    #[serde(rename = "unseenCount")]
    pub unseen_count: i32,
    #[serde(rename = "topScorer")]
    pub top_scorer: Option<String>,
    #[serde(rename = "recentPlayers")]
    pub recent_players: Vec<String>,
    #[serde(rename = "latestResult")]
    pub latest_result: Option<QuizResultPreview>,
    #[serde(rename = "bundleSize")]
    pub bundle_size: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum QuizStatus {
    #[serde(rename = "ACTIVE")]
    Active,
    #[serde(rename = "ENDED")]
    Ended,
    #[serde(rename = "EXPIRED")]
    Expired,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizResultPreview {
    pub name: String,
    pub score: i32,
    #[serde(rename = "playedAt")]
    pub played_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizDetails {
    pub summary: QuizSummary,
    pub period: StatsPeriod,
    pub questions: Vec<QuizQuestion>,
    pub results: Vec<QuizResult>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizQuestion {
    #[serde(rename = "type")]
    pub r#type: QuizQuestionType,
    pub prompt: String,
    pub variants: Vec<QuizQuestionVariant>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizQuestionVariant {
    pub options: Vec<String>,
    #[serde(rename = "correctOption")]
    pub correct_option: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizResult {
    pub id: PlatformUUID,
    pub name: String,
    pub score: i32,
    #[serde(rename = "rightCount")]
    pub right_count: i32,
    #[serde(rename = "playedAt")]
    pub played_at: i64,
    pub seen: bool,
    pub answers: Vec<QuizAnswer>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QuizAnswer {
    pub variant: i32,
    pub option: i32,
    pub ms: i64,
    pub points: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HandshakeResponse {
    pub secure: bool,
    #[serde(rename = "sslSupported")]
    pub ssl_supported: bool,
    #[serde(rename = "apiVersion")]
    pub api_version: i32,
    #[serde(rename = "uiSchemaVersion")]
    pub ui_schema_version: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HueBridgeCandidate {
    #[serde(rename = "bridgeId")]
    pub bridge_id: Option<String>,
    pub ip: String,
    #[serde(rename = "modelId")]
    pub model_id: Option<String>,
    pub paired: bool,
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HueBridgeInfo {
    pub id: PlatformUUID,
    #[serde(rename = "bridgeId")]
    pub bridge_id: String,
    pub ip: String,
    pub name: String,
    #[serde(rename = "modelId")]
    pub model_id: Option<String>,
    #[serde(rename = "lastSeen")]
    pub last_seen: Option<i64>,
    #[serde(rename = "lastError")]
    pub last_error: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HuePairingStatus {
    pub state: HuePairingState,
    pub message: Option<String>,
    pub bridge: Option<HueBridgeInfo>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum HuePairingState {
    #[serde(rename = "CONNECTING")]
    Connecting,
    #[serde(rename = "WAITING_FOR_BUTTON")]
    WaitingForButton,
    #[serde(rename = "PAIRED")]
    Paired,
    #[serde(rename = "TIMEOUT")]
    Timeout,
    #[serde(rename = "ERROR")]
    Error,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HueTarget {
    #[serde(rename = "type")]
    pub r#type: HueTargetType,
    pub id: String,
    pub name: String,
    #[serde(rename = "groupedLightId")]
    pub grouped_light_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum HueTargetType {
    #[serde(rename = "LIGHT")]
    Light,
    #[serde(rename = "ROOM")]
    Room,
    #[serde(rename = "ZONE")]
    Zone,
    #[serde(rename = "ENTERTAINMENT")]
    Entertainment,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HueScene {
    pub id: String,
    pub name: String,
    #[serde(rename = "groupType")]
    pub group_type: HueTargetType,
    #[serde(rename = "groupId")]
    pub group_id: String,
    #[serde(rename = "groupName")]
    pub group_name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HueUserLink {
    #[serde(rename = "bridgeId")]
    pub bridge_id: PlatformUUID,
    pub enabled: bool,
    pub targets: Vec<HueTarget>,
    pub intensity: HueIntensity,
    #[serde(rename = "transitionMode")]
    pub transition_mode: HueTransitionMode,
    #[serde(rename = "transitionMs")]
    pub transition_ms: i32,
    #[serde(rename = "onStop")]
    pub on_stop: HueStopMode,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
    pub motion: HueMotionMode,
    #[serde(rename = "latencyMs")]
    pub latency_ms: i32,
    #[serde(rename = "stopScenes")]
    pub stop_scenes: Vec<HueScene>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum HueIntensity {
    #[serde(rename = "LOW")]
    Low,
    #[serde(rename = "MEDIUM")]
    Medium,
    #[serde(rename = "HIGH")]
    High,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum HueTransitionMode {
    #[serde(rename = "FIXED")]
    Fixed,
    #[serde(rename = "BPM")]
    Bpm,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum HueStopMode {
    #[serde(rename = "KEEP")]
    Keep,
    #[serde(rename = "OFF")]
    Off,
    #[serde(rename = "SCENE")]
    Scene,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum HueMotionMode {
    #[serde(rename = "OFF")]
    Off,
    #[serde(rename = "SLOW")]
    Slow,
    #[serde(rename = "TEMPO")]
    Tempo,
    #[serde(rename = "BASS")]
    Bass,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HueStatus {
    #[serde(rename = "lastCommandAt")]
    pub last_command_at: Option<i64>,
    #[serde(rename = "lastError")]
    pub last_error: Option<String>,
    #[serde(rename = "currentColors")]
    pub current_colors: Vec<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Image {
    pub id: PlatformUUID,
    pub path: String,
    #[serde(rename = "imageHash")]
    pub image_hash: String,
    pub origin: String,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    #[serde(rename = "byteSize")]
    pub byte_size: Option<i64>,
    #[serde(rename = "primaryColor")]
    pub primary_color: Option<i32>,
    pub luminance: Option<Double>,
    pub palette: Option<Vec<i32>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsertableImage {
    pub data: serde_bytes::ByteBuf,
    #[serde(rename = "imageHash")]
    pub image_hash: String,
    pub origin: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MosaicGenerationResponse {
    pub progress: Double,
    pub status: String,
    pub chunk: Option<serde_bytes::ByteBuf>,
    #[serde(rename = "isLast")]
    pub is_last: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenBackupState {
    pub config: ListenBackupConfig,
    #[serde(rename = "hasKey")]
    pub has_key: bool,
    #[serde(rename = "serverId")]
    pub server_id: PlatformUUID,
    #[serde(rename = "lastSyncAt")]
    pub last_sync_at: Option<i64>,
    #[serde(rename = "lastSyncedUpdatedAt")]
    pub last_synced_updated_at: i64,
    #[serde(rename = "lastSyncedCount")]
    pub last_synced_count: i32,
    #[serde(rename = "lastError")]
    pub last_error: Option<String>,
    #[serde(rename = "pendingCount")]
    pub pending_count: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenBackupConfig {
    pub enabled: bool,
    pub url: String,
    pub key: Option<String>,
    #[serde(rename = "batchSize")]
    pub batch_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenBackupConnectionTest {
    pub ok: bool,
    pub message: Option<String>,
    #[serde(rename = "remoteListenCount")]
    pub remote_listen_count: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenBackupRemoteServer {
    #[serde(rename = "serverId")]
    pub server_id: PlatformUUID,
    #[serde(rename = "listenCount")]
    pub listen_count: i64,
    #[serde(rename = "lastReceivedAt")]
    pub last_received_at: Option<i64>,
    #[serde(rename = "isThisServer")]
    pub is_this_server: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenBackupRestoreResult {
    #[serde(rename = "sourceServerId")]
    pub source_server_id: PlatformUUID,
    pub fetched: i32,
    pub inserted: i32,
    #[serde(rename = "alreadyPresent")]
    pub already_present: i32,
    pub reassigned: i32,
    #[serde(rename = "skippedUnknownUser")]
    pub skipped_unknown_user: i32,
    #[serde(rename = "withoutSong")]
    pub without_song: i32,
    pub adopted: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenBrainzStatus {
    pub username: String,
    pub enabled: bool,
    #[serde(rename = "lastListenedAt")]
    pub last_listened_at: Option<i64>,
    #[serde(rename = "lastSyncedAt")]
    pub last_synced_at: Option<i64>,
    #[serde(rename = "matchedListenCount")]
    pub matched_listen_count: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenedSong {
    pub song: UserSong,
    #[serde(rename = "listenedAt")]
    pub listened_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum StatsRange {
    #[serde(rename = "DAY")]
    Day,
    #[serde(rename = "WEEK")]
    Week,
    #[serde(rename = "LAST_WEEK")]
    LastWeek,
    #[serde(rename = "MONTH")]
    Month,
    #[serde(rename = "LAST_MONTH")]
    LastMonth,
    #[serde(rename = "YEAR")]
    Year,
    #[serde(rename = "LAST_YEAR")]
    LastYear,
    #[serde(rename = "ALL_TIME")]
    AllTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum TopOrder {
    #[serde(rename = "LISTEN_COUNT")]
    ListenCount,
    #[serde(rename = "LISTENED_MS")]
    ListenedMs,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListeningStats {
    pub range: Option<StatsRange>,
    pub timezone: String,
    #[serde(rename = "rangeStart")]
    pub range_start: i64,
    #[serde(rename = "rangeEnd")]
    pub range_end: i64,
    #[serde(rename = "listenCount")]
    pub listen_count: i64,
    #[serde(rename = "listenedMs")]
    pub listened_ms: i64,
    pub comparison: Option<RangeComparison>,
    #[serde(rename = "uniqueSongs")]
    pub unique_songs: i32,
    #[serde(rename = "uniqueArtists")]
    pub unique_artists: i32,
    #[serde(rename = "uniqueAlbums")]
    pub unique_albums: i32,
    #[serde(rename = "topSongs")]
    pub top_songs: Vec<TopSongEntry>,
    #[serde(rename = "topArtists")]
    pub top_artists: Vec<TopArtistEntry>,
    #[serde(rename = "topAlbums")]
    pub top_albums: Vec<TopAlbumEntry>,
    #[serde(rename = "listenClock")]
    pub listen_clock: ListenClock,
    pub streaks: ListeningStreaks,
    pub discoveries: Discoveries,
    pub period: Option<StatsPeriod>,
    pub months: Option<Vec<MonthStats>>,
    pub days: Option<Vec<DayStats>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RangeComparison {
    #[serde(rename = "previousStart")]
    pub previous_start: i64,
    #[serde(rename = "previousEnd")]
    pub previous_end: i64,
    #[serde(rename = "previousCount")]
    pub previous_count: i64,
    #[serde(rename = "percentChange")]
    pub percent_change: Option<Double>,
    #[serde(rename = "previousListenedMs")]
    pub previous_listened_ms: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TopSongEntry {
    #[serde(rename = "songId")]
    pub song_id: Option<PlatformUUID>,
    pub title: String,
    #[serde(rename = "artistName")]
    pub artist_name: Option<String>,
    #[serde(rename = "albumName")]
    pub album_name: Option<String>,
    #[serde(rename = "coverId")]
    pub cover_id: Option<PlatformUUID>,
    #[serde(rename = "listenCount")]
    pub listen_count: i64,
    #[serde(rename = "recordingMbid")]
    pub recording_mbid: Option<PlatformUUID>,
    #[serde(rename = "recordingMsid")]
    pub recording_msid: Option<PlatformUUID>,
    #[serde(rename = "listenedMs")]
    pub listened_ms: i64,
    #[serde(rename = "firstListenedAt")]
    pub first_listened_at: Option<i64>,
    pub versions: Vec<TopSongEntry>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TopArtistEntry {
    #[serde(rename = "artistId")]
    pub artist_id: Option<PlatformUUID>,
    pub name: String,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "listenCount")]
    pub listen_count: i64,
    #[serde(rename = "listenedMs")]
    pub listened_ms: i64,
    #[serde(rename = "firstListenedAt")]
    pub first_listened_at: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TopAlbumEntry {
    #[serde(rename = "albumId")]
    pub album_id: Option<PlatformUUID>,
    pub name: String,
    #[serde(rename = "coverId")]
    pub cover_id: Option<PlatformUUID>,
    #[serde(rename = "listenCount")]
    pub listen_count: i64,
    #[serde(rename = "listenedMs")]
    pub listened_ms: i64,
    #[serde(rename = "artistName")]
    pub artist_name: Option<String>,
    #[serde(rename = "artistId")]
    pub artist_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenClock {
    #[serde(rename = "hourOfDay")]
    pub hour_of_day: Vec<i64>,
    #[serde(rename = "dayOfWeek")]
    pub day_of_week: Vec<i64>,
    #[serde(rename = "weekHourGrid")]
    pub week_hour_grid: Vec<Vec<i64>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListeningStreaks {
    #[serde(rename = "currentStreakDays")]
    pub current_streak_days: i32,
    #[serde(rename = "longestStreakDays")]
    pub longest_streak_days: i32,
    #[serde(rename = "longestStreakInRangeDays")]
    pub longest_streak_in_range_days: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Discoveries {
    pub songs: Vec<TopSongEntry>,
    pub artists: Vec<TopArtistEntry>,
    #[serde(rename = "discoveredArtistCount")]
    pub discovered_artist_count: i32,
    #[serde(rename = "discoveredSongCount")]
    pub discovered_song_count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MonthStats {
    pub month: i32,
    #[serde(rename = "listenCount")]
    pub listen_count: i64,
    #[serde(rename = "listenedMs")]
    pub listened_ms: i64,
    #[serde(rename = "topArtist")]
    pub top_artist: Option<TopArtistEntry>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DayStats {
    pub date: String,
    #[serde(rename = "listenCount")]
    pub listen_count: i64,
    #[serde(rename = "listenedMs")]
    pub listened_ms: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LinkUnmatchedTrackRequest {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "recordingMsid")]
    pub recording_msid: Option<PlatformUUID>,
    #[serde(rename = "recordingMbid")]
    pub recording_mbid: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LinkUnmatchedTrackResult {
    #[serde(rename = "linkedListens")]
    pub linked_listens: i32,
    #[serde(rename = "submittedToListenBrainz")]
    pub submitted_to_listen_brainz: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UnmatchedListenGroup {
    #[serde(rename = "recordingMbid")]
    pub recording_mbid: Option<PlatformUUID>,
    #[serde(rename = "recordingMsid")]
    pub recording_msid: Option<PlatformUUID>,
    #[serde(rename = "trackName")]
    pub track_name: Option<String>,
    #[serde(rename = "artistName")]
    pub artist_name: Option<String>,
    #[serde(rename = "releaseName")]
    pub release_name: Option<String>,
    #[serde(rename = "listenCount")]
    pub listen_count: i64,
    #[serde(rename = "listenedMs")]
    pub listened_ms: i64,
    #[serde(rename = "lastListenedAt")]
    pub last_listened_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LinkedListenGroup {
    pub key: LinkedListenGroupKey,
    #[serde(rename = "trackName")]
    pub track_name: Option<String>,
    #[serde(rename = "artistName")]
    pub artist_name: Option<String>,
    #[serde(rename = "releaseName")]
    pub release_name: Option<String>,
    #[serde(rename = "listenCount")]
    pub listen_count: i64,
    #[serde(rename = "listenedMs")]
    pub listened_ms: i64,
    #[serde(rename = "lastListenedAt")]
    pub last_listened_at: i64,
    #[serde(rename = "linkedManually")]
    pub linked_manually: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LinkedListenGroupKey {
    pub source: ListenGroupSource,
    #[serde(rename = "playedSongId")]
    pub played_song_id: Option<PlatformUUID>,
    #[serde(rename = "recordingMbid")]
    pub recording_mbid: Option<PlatformUUID>,
    #[serde(rename = "recordingMsid")]
    pub recording_msid: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ListenGroupSource {
    #[serde(rename = "LOCAL")]
    Local,
    #[serde(rename = "LISTENBRAINZ")]
    Listenbrainz,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LyricsCandidate {
    pub id: PlatformUUID,
    #[serde(rename = "songId")]
    pub song_id: Option<PlatformUUID>,
    pub provider: LyricsProviderInfo,
    #[serde(rename = "syncLevel")]
    pub sync_level: LyricsSyncLevel,
    pub instrumental: bool,
    pub match: LyricsMatch,
    #[serde(rename = "durationGapSec")]
    pub duration_gap_sec: Option<i32>,
    pub rank: i32,
    pub preferred: bool,
    #[serde(rename = "fetchedAt")]
    pub fetched_at: PlatformDate,
    pub plain: String,
    pub lyrics: Option<SyncedLyrics>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LyricsProviderInfo {
    pub id: String,
    pub name: String,
    pub url: Option<String>,
    pub enabled: bool,
    pub priority: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum LyricsMatch {
    #[serde(rename = "VERIFIED")]
    Verified,
    #[serde(rename = "PROVIDER")]
    Provider,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SyncedLyrics {
    pub lines: Vec<LyricLine>,
    pub voices: std::collections::HashMap<String, LyricVoice>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LyricLine {
    #[serde(rename = "startTime")]
    pub start_time: String,
    #[serde(rename = "endTime")]
    pub end_time: String,
    pub words: Vec<LyricWord>,
    pub text: Option<String>,
    pub voice: Option<String>,
    pub background: bool,
    pub group: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LyricWord {
    pub text: String,
    #[serde(rename = "startTime")]
    pub start_time: String,
    #[serde(rename = "endTime")]
    pub end_time: String,
    pub chars: Option<Vec<LyricChar>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LyricChar {
    pub char: String,
    #[serde(rename = "startTime")]
    pub start_time: String,
    #[serde(rename = "endTime")]
    pub end_time: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LyricVoice {
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: LyricVoiceType,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum LyricVoiceType {
    #[serde(rename = "PERSON")]
    Person,
    #[serde(rename = "GROUP")]
    Group,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LyricsSearchResult {
    pub candidates: Vec<LyricsCandidate>,
    #[serde(rename = "defaultCandidateId")]
    pub default_candidate_id: Option<PlatformUUID>,
    pub pending: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LyricsImport {
    pub format: LyricsImportFormat,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum LyricsImportFormat {
    #[serde(rename = "LRC")]
    Lrc,
    #[serde(rename = "TTML")]
    Ttml,
    #[serde(rename = "LYRICSFILE")]
    Lyricsfile,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RemoteServerPaths {
    #[serde(rename = "tracksPath")]
    pub tracks_path: Option<String>,
    #[serde(rename = "albumsPath")]
    pub albums_path: Option<String>,
    #[serde(rename = "playlistsPath")]
    pub playlists_path: Option<String>,
    #[serde(rename = "customAudioPath")]
    pub custom_audio_path: Option<String>,
    #[serde(rename = "secondaryTracksPaths")]
    pub secondary_tracks_paths: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Song {
    pub id: PlatformUUID,
    pub title: String,
    pub artists: Vec<ArtistCredit>,
    pub album: Option<Album>,
    pub duration: i64,
    pub explicit: bool,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<PlatformDateTime>,
    pub path: String,
    #[serde(rename = "originalUrl")]
    pub original_url: String,
    #[serde(rename = "trackNumber")]
    pub track_number: i32,
    #[serde(rename = "discNumber")]
    pub disc_number: i32,
    pub copyright: String,
    pub audio: Option<AudioInfo>,
    pub atmos: Option<AudioInfo>,
    #[serde(rename = "coverId")]
    pub cover_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    #[serde(rename = "musicBrainzId")]
    pub music_brainz_id: Option<PlatformUUID>,
    pub isrc: Option<String>,
    pub genres: Vec<Genre>,
    #[serde(rename = "animatedCoverId")]
    pub animated_cover_id: Option<PlatformUUID>,
    #[serde(rename = "animatedCoverImageId")]
    pub animated_cover_image_id: Option<PlatformUUID>,
    #[serde(rename = "animatedCoverBlurHash")]
    pub animated_cover_blur_hash: Option<String>,
    #[serde(rename = "audioStartMs")]
    pub audio_start_ms: Option<i64>,
    pub tags: Vec<TitleTag>,
    #[serde(rename = "lyricsInfo")]
    pub lyrics_info: Option<SongLyricsInfo>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ArtistSplitAlias {
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Playlist {
    pub id: PlatformUUID,
    pub name: String,
    pub songs: Vec<PlatformUUID>,
    #[serde(rename = "totalDuration")]
    pub total_duration: i64,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct User {
    pub id: PlatformUUID,
    pub username: String,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    #[serde(rename = "isAdmin")]
    pub is_admin: bool,
    pub capabilities: Vec<UserCapability>,
    #[serde(rename = "profileImageId")]
    pub profile_image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserPasswordHash {
    pub id: PlatformUUID,
    #[serde(rename = "passwordHash")]
    pub password_hash: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaybackState {
    pub queue: Vec<QueueEntry>,
    #[serde(rename = "currentIndex")]
    pub current_index: i32,
    #[serde(rename = "isPlaying")]
    pub is_playing: bool,
    #[serde(rename = "positionMs")]
    pub position_ms: i64,
    #[serde(rename = "isShuffled")]
    pub is_shuffled: bool,
    #[serde(rename = "repeatMode")]
    pub repeat_mode: RepeatMode,
    #[serde(rename = "sourceId")]
    pub source_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QueueEntry {
    #[serde(rename = "queueId")]
    pub queue_id: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum RepeatMode {
    #[serde(rename = "OFF")]
    Off,
    #[serde(rename = "ALL")]
    All,
    #[serde(rename = "ONE")]
    One,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaylistEntry {
    pub id: PlatformUUID,
    pub name: String,
    pub duration: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PodcastShow {
    pub id: PlatformUUID,
    pub source: PodcastSource,
    #[serde(rename = "feedUrl")]
    pub feed_url: Option<String>,
    #[serde(rename = "localPath")]
    pub local_path: Option<String>,
    pub title: String,
    pub description: String,
    pub author: Option<String>,
    pub language: Option<String>,
    pub link: Option<String>,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    pub explicit: bool,
    #[serde(rename = "deliveryMode")]
    pub delivery_mode: PodcastDeliveryMode,
    #[serde(rename = "keepEpisodes")]
    pub keep_episodes: Option<i32>,
    pub retention: PodcastRetention,
    #[serde(rename = "lastFetchedAt")]
    pub last_fetched_at: Option<i64>,
    #[serde(rename = "lastFetchError")]
    pub last_fetch_error: Option<String>,
    #[serde(rename = "episodeCount")]
    pub episode_count: i32,
    #[serde(rename = "subscriberCount")]
    pub subscriber_count: i32,
    pub subscribed: bool,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum PodcastSource {
    #[serde(rename = "FEED")]
    Feed,
    #[serde(rename = "LOCAL")]
    Local,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum PodcastDeliveryMode {
    #[serde(rename = "STREAM")]
    Stream,
    #[serde(rename = "IMPORT")]
    Import,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum PodcastRetention {
    #[serde(rename = "NEWEST")]
    Newest,
    #[serde(rename = "UNLISTENED")]
    Unlistened,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PodcastIndexResult {
    #[serde(rename = "indexId")]
    pub index_id: String,
    #[serde(rename = "indexName")]
    pub index_name: String,
    #[serde(rename = "feedUrl")]
    pub feed_url: String,
    pub title: String,
    pub description: String,
    pub author: Option<String>,
    #[serde(rename = "imageUrl")]
    pub image_url: Option<String>,
    pub link: Option<String>,
    pub language: Option<String>,
    #[serde(rename = "episodeCount")]
    pub episode_count: Option<i32>,
    #[serde(rename = "lastPublishedAt")]
    pub last_published_at: Option<i64>,
    pub explicit: bool,
    pub categories: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PodcastIndexInfo {
    pub id: String,
    pub name: String,
    pub configured: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PodcastEpisode {
    pub id: PlatformUUID,
    #[serde(rename = "showId")]
    pub show_id: PlatformUUID,
    #[serde(rename = "showTitle")]
    pub show_title: String,
    pub guid: String,
    pub title: String,
    pub description: String,
    pub link: Option<String>,
    #[serde(rename = "publishedAt")]
    pub published_at: i64,
    #[serde(rename = "durationMs")]
    pub duration_ms: Option<i64>,
    #[serde(rename = "enclosureUrl")]
    pub enclosure_url: Option<String>,
    #[serde(rename = "enclosureType")]
    pub enclosure_type: Option<String>,
    #[serde(rename = "enclosureLength")]
    pub enclosure_length: Option<i64>,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "showImageId")]
    pub show_image_id: Option<PlatformUUID>,
    #[serde(rename = "seasonNumber")]
    pub season_number: Option<i32>,
    #[serde(rename = "episodeNumber")]
    pub episode_number: Option<i32>,
    #[serde(rename = "episodeType")]
    pub episode_type: PodcastEpisodeType,
    pub explicit: bool,
    #[serde(rename = "importState")]
    pub import_state: PodcastImportState,
    pub imported: bool,
    #[serde(rename = "importedAt")]
    pub imported_at: Option<i64>,
    #[serde(rename = "fileSize")]
    pub file_size: Option<i64>,
    pub format: Option<String>,
    #[serde(rename = "hasTranscript")]
    pub has_transcript: bool,
    pub progress: Option<PodcastEpisodeProgress>,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum PodcastEpisodeType {
    #[serde(rename = "FULL")]
    Full,
    #[serde(rename = "TRAILER")]
    Trailer,
    #[serde(rename = "BONUS")]
    Bonus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum PodcastImportState {
    #[serde(rename = "NONE")]
    None,
    #[serde(rename = "QUEUED")]
    Queued,
    #[serde(rename = "IMPORTING")]
    Importing,
    #[serde(rename = "IMPORTED")]
    Imported,
    #[serde(rename = "FAILED")]
    Failed,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PodcastEpisodeProgress {
    #[serde(rename = "episodeId")]
    pub episode_id: PlatformUUID,
    #[serde(rename = "showId")]
    pub show_id: PlatformUUID,
    #[serde(rename = "positionMs")]
    pub position_ms: i64,
    #[serde(rename = "durationMs")]
    pub duration_ms: Option<i64>,
    pub completed: bool,
    #[serde(rename = "lastPlayedAt")]
    pub last_played_at: i64,
    #[serde(rename = "updatedAt")]
    pub updated_at: i64,
    #[serde(rename = "deviceId")]
    pub device_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EpisodePlaybackReport {
    #[serde(rename = "episodeId")]
    pub episode_id: PlatformUUID,
    #[serde(rename = "positionMs")]
    pub position_ms: i64,
    #[serde(rename = "durationMs")]
    pub duration_ms: Option<i64>,
    pub completed: bool,
    #[serde(rename = "deviceId")]
    pub device_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PodcastShowSettings {
    #[serde(rename = "deliveryMode")]
    pub delivery_mode: PodcastDeliveryMode,
    #[serde(rename = "keepEpisodes")]
    pub keep_episodes: Option<i32>,
    pub retention: PodcastRetention,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PodcastScanResult {
    pub shows: i32,
    #[serde(rename = "episodesAdded")]
    pub episodes_added: i32,
    #[serde(rename = "episodesUpdated")]
    pub episodes_updated: i32,
    #[serde(rename = "episodesRemoved")]
    pub episodes_removed: i32,
    #[serde(rename = "showsRemoved")]
    pub shows_removed: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PodcastTranscript {
    pub id: PlatformUUID,
    #[serde(rename = "episodeId")]
    pub episode_id: PlatformUUID,
    #[serde(rename = "type")]
    pub r#type: String,
    pub language: Option<String>,
    pub rel: Option<String>,
    pub available: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PodcastTranscriptContent {
    pub transcript: PodcastTranscript,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QueueInfo {
    pub version: i64,
    #[serde(rename = "modifiedAt")]
    pub modified_at: i64,
    #[serde(rename = "modifiedBySessionId")]
    pub modified_by_session_id: Option<PlatformUUID>,
    #[serde(rename = "modifiedByDeviceName")]
    pub modified_by_device_name: Option<String>,
    #[serde(rename = "currentIndex")]
    pub current_index: i32,
    #[serde(rename = "isShuffled")]
    pub is_shuffled: bool,
    #[serde(rename = "repeatMode")]
    pub repeat_mode: RepeatMode,
    #[serde(rename = "sourceId")]
    pub source_id: Option<String>,
    pub total: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QueueItem {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "queueId")]
    pub queue_id: i64,
    pub position: i32,
    #[serde(rename = "shuffledPosition")]
    pub shuffled_position: Option<i32>,
    #[serde(rename = "userAdded")]
    pub user_added: bool,
    pub song: Option<UserSong>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QueueUploadStart {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QueueMeta {
    #[serde(rename = "currentIndex")]
    pub current_index: i32,
    #[serde(rename = "isShuffled")]
    pub is_shuffled: bool,
    #[serde(rename = "repeatMode")]
    pub repeat_mode: RepeatMode,
    #[serde(rename = "sourceId")]
    pub source_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QueueWriteResult {
    pub info: QueueInfo,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QueueSyncDevice {
    #[serde(rename = "sessionId")]
    pub session_id: PlatformUUID,
    #[serde(rename = "deviceName")]
    pub device_name: String,
    pub enabled: bool,
    #[serde(rename = "lastSyncedVersion")]
    pub last_synced_version: i64,
    #[serde(rename = "lastSyncAt")]
    pub last_sync_at: i64,
    #[serde(rename = "lastActive")]
    pub last_active: i64,
    #[serde(rename = "isCurrent")]
    pub is_current: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RadioChannel {
    pub id: PlatformUUID,
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    pub enabled: bool,
    pub position: i32,
    pub discovery: bool,
    #[serde(rename = "songCount")]
    pub song_count: i32,
    #[serde(rename = "artistCount")]
    pub artist_count: i32,
    #[serde(rename = "albumCount")]
    pub album_count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RadioChannelSearchResults {
    pub songs: PaginatedResponse<RadioChannelSongMatch>,
    pub artists: PaginatedResponse<Artist>,
    pub albums: PaginatedResponse<Album>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RadioChannelSongMatch {
    pub song: UserSong,
    #[serde(rename = "directMember")]
    pub direct_member: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsertableRadioChannel {
    pub name: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub position: i32,
    pub discovery: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum RadioChannelItemType {
    #[serde(rename = "SONG")]
    Song,
    #[serde(rename = "ALBUM")]
    Album,
    #[serde(rename = "ARTIST")]
    Artist,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum RadioType {
    #[serde(rename = "RANDOM")]
    Random,
    #[serde(rename = "LAST_WEEK")]
    LastWeek,
    #[serde(rename = "LAST_MONTH")]
    LastMonth,
    #[serde(rename = "LAST_YEAR")]
    LastYear,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RadioSeed {
    #[serde(rename = "songIds")]
    pub song_ids: Vec<PlatformUUID>,
    #[serde(rename = "playlistId")]
    pub playlist_id: Option<PlatformUUID>,
    #[serde(rename = "albumId")]
    pub album_id: Option<PlatformUUID>,
    #[serde(rename = "artistId")]
    pub artist_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum RecommendationWindow {
    #[serde(rename = "DAY")]
    Day,
    #[serde(rename = "WEEK")]
    Week,
    #[serde(rename = "MONTH")]
    Month,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MoodSummary {
    pub mood: String,
    pub count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FollowedArtist {
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    pub name: String,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecentRelease {
    #[serde(rename = "releaseId")]
    pub release_id: PlatformUUID,
    #[serde(rename = "artistId")]
    pub artist_id: PlatformUUID,
    #[serde(rename = "artistName")]
    pub artist_name: String,
    #[serde(rename = "artistIds")]
    pub artist_ids: Vec<PlatformUUID>,
    pub title: String,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<PlatformDate>,
    #[serde(rename = "type")]
    pub r#type: ReleaseType,
    #[serde(rename = "imageId")]
    pub image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    pub links: Vec<String>,
    #[serde(rename = "albumId")]
    pub album_id: Option<PlatformUUID>,
    #[serde(rename = "songId")]
    pub song_id: Option<PlatformUUID>,
    pub source: ReleaseSource,
    pub upcoming: bool,
    pub hidden: bool,
    pub suspect: bool,
    #[serde(rename = "suspectReason")]
    pub suspect_reason: Option<String>,
    #[serde(rename = "recordLabel")]
    pub record_label: Option<String>,
    pub copyright: Option<String>,
    pub versions: Vec<RecentRelease>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ReleaseType {
    Album,
    Single,
    #[serde(rename = "EP")]
    Ep,
    Broadcast,
    Other,
    Unknown,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ReleaseSource {
    MusicBrainz,
    Apple,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RemotePlaybackStatus {
    #[serde(rename = "songId")]
    pub song_id: Option<PlatformUUID>,
    #[serde(rename = "isPlaying")]
    pub is_playing: bool,
    #[serde(rename = "positionMs")]
    pub position_ms: i64,
    #[serde(rename = "durationMs")]
    pub duration_ms: Option<i64>,
    #[serde(rename = "isShuffled")]
    pub is_shuffled: bool,
    #[serde(rename = "repeatMode")]
    pub repeat_mode: RepeatMode,
    pub volume: Option<Float>,
    #[serde(rename = "currentQueueId")]
    pub current_queue_id: Option<i64>,
    #[serde(rename = "queueVersion")]
    pub queue_version: Option<i64>,
    #[serde(rename = "reportedAt")]
    pub reported_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaybackCommand {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RemoteServerConfig {
    pub host: String,
    pub port: i32,
    pub username: String,
    pub password: String,
    pub secure: bool,
    pub quality: i32,
    #[serde(rename = "playlistIds")]
    pub playlist_ids: Option<Vec<PlatformUUID>>,
    #[serde(rename = "userPlaylistIds")]
    pub user_playlist_ids: Option<Vec<PlatformUUID>>,
    #[serde(rename = "likedByUserIds")]
    pub liked_by_user_ids: Option<Vec<PlatformUUID>>,
    #[serde(rename = "useProxy")]
    pub use_proxy: bool,
    #[serde(rename = "proxyInstanceId")]
    pub proxy_instance_id: Option<String>,
    #[serde(rename = "targetUserId")]
    pub target_user_id: Option<PlatformUUID>,
    #[serde(rename = "isImport")]
    pub is_import: bool,
    #[serde(rename = "importUsers")]
    pub import_users: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ServerStats {
    #[serde(rename = "songCount")]
    pub song_count: i32,
    #[serde(rename = "albumCount")]
    pub album_count: i32,
    #[serde(rename = "artistCount")]
    pub artist_count: i32,
    #[serde(rename = "imagesCount")]
    pub images_count: i32,
    #[serde(rename = "animatedImagesCount")]
    pub animated_images_count: i32,
    #[serde(rename = "playlistCount")]
    pub playlist_count: i32,
    #[serde(rename = "totalFileSize")]
    pub total_file_size: i64,
    #[serde(rename = "indexedFileSize")]
    pub indexed_file_size: i64,
    #[serde(rename = "imagesFileSize")]
    pub images_file_size: i64,
    #[serde(rename = "animatedImagesFileSize")]
    pub animated_images_file_size: i64,
    #[serde(rename = "averageSizePerSong")]
    pub average_size_per_song: i64,
    #[serde(rename = "totalDuration")]
    pub total_duration: i64,
    #[serde(rename = "podcastShowCount")]
    pub podcast_show_count: i32,
    #[serde(rename = "podcastEpisodeCount")]
    pub podcast_episode_count: i32,
    #[serde(rename = "podcastImportedEpisodeCount")]
    pub podcast_imported_episode_count: i32,
    #[serde(rename = "podcastFileSize")]
    pub podcast_file_size: i64,
    #[serde(rename = "transcodeStats")]
    pub transcode_stats: Vec<TranscodeStats>,
    #[serde(rename = "musicBrainzCache")]
    pub music_brainz_cache: MusicBrainzCacheStats,
    pub version: Version,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TranscodeStats {
    pub bitrate: i32,
    pub format: AudioFormat,
    pub count: i32,
    #[serde(rename = "totalSize")]
    pub total_size: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum AudioFormat {
    #[serde(rename = "OPUS")]
    Opus,
    #[serde(rename = "AAC")]
    Aac,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzCacheStats {
    #[serde(rename = "artistCount")]
    pub artist_count: i32,
    #[serde(rename = "staleArtistCount")]
    pub stale_artist_count: i32,
    #[serde(rename = "releaseGroupCount")]
    pub release_group_count: i32,
    #[serde(rename = "staleReleaseGroupCount")]
    pub stale_release_group_count: i32,
    #[serde(rename = "releaseCount")]
    pub release_count: i32,
    #[serde(rename = "staleReleaseCount")]
    pub stale_release_count: i32,
    #[serde(rename = "recordingCount")]
    pub recording_count: i32,
    #[serde(rename = "staleRecordingCount")]
    pub stale_recording_count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Version {
    pub version: String,
    #[serde(rename = "buildTime")]
    pub build_time: String,
    #[serde(rename = "commitHash")]
    pub commit_hash: String,
    pub runtime: String,
    pub kernel: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MirrorProgress {
    #[serde(rename = "currentTask")]
    pub current_task: String,
    #[serde(rename = "processedItems")]
    pub processed_items: i32,
    #[serde(rename = "totalItems")]
    pub total_items: i32,
    #[serde(rename = "isFinished")]
    pub is_finished: bool,
    pub error: Option<String>,
    #[serde(rename = "currentItem")]
    pub current_item: Option<String>,
    #[serde(rename = "currentItemProgress")]
    pub current_item_progress: Option<Float>,
    pub speed: Option<String>,
    pub eta: Option<String>,
    #[serde(rename = "statusMessage")]
    pub status_message: Option<String>,
    #[serde(rename = "syncBreakdown")]
    pub sync_breakdown: Option<SyncBreakdown>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SyncBreakdown {
    pub songs: i32,
    #[serde(rename = "existingSongs")]
    pub existing_songs: i32,
    pub artists: i32,
    #[serde(rename = "existingArtists")]
    pub existing_artists: i32,
    pub albums: i32,
    #[serde(rename = "existingAlbums")]
    pub existing_albums: i32,
    pub images: i32,
    #[serde(rename = "existingImages")]
    pub existing_images: i32,
    pub playlists: i32,
    #[serde(rename = "existingPlaylists")]
    pub existing_playlists: i32,
    #[serde(rename = "userPlaylists")]
    pub user_playlists: i32,
    #[serde(rename = "existingUserPlaylists")]
    pub existing_user_playlists: i32,
    pub errors: i32,
    #[serde(rename = "failedItems")]
    pub failed_items: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProxyInstanceInfo {
    pub id: String,
    pub name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RpcCallTotal {
    pub service: String,
    pub method: String,
    pub username: Option<String>,
    pub count: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RpcCallStat {
    pub service: String,
    pub method: String,
    pub username: Option<String>,
    #[serde(rename = "bucketStart")]
    pub bucket_start: i64,
    pub count: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RpcCallEvent {
    pub service: String,
    pub method: String,
    pub username: Option<String>,
    pub timestamp: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaskConfiguration {
    pub key: String,
    pub name: String,
    pub enabled: bool,
    pub trigger: TriggerDefinition,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TriggerDefinition {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaskOverview {
    pub key: Option<String>,
    pub id: Option<PlatformUUID>,
    pub name: String,
    pub kind: TaskKind,
    pub enabled: bool,
    pub trigger: Option<TriggerDefinition>,
    #[serde(rename = "dependsOn")]
    pub depends_on: Option<String>,
    #[serde(rename = "nextRunAt")]
    pub next_run_at: Option<i64>,
    #[serde(rename = "estimatedNextRunAt")]
    pub estimated_next_run_at: Option<i64>,
    pub running: Option<ScheduledTaskLog>,
    #[serde(rename = "recentRuns")]
    pub recent_runs: Vec<TaskRunSummary>,
    pub health: Option<TaskHealthCheck>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum TaskKind {
    #[serde(rename = "CRON")]
    Cron,
    #[serde(rename = "INTERVAL")]
    Interval,
    #[serde(rename = "AFTER_TASK")]
    AfterTask,
    #[serde(rename = "MANUAL")]
    Manual,
    #[serde(rename = "ONE_OFF")]
    OneOff,
    #[serde(rename = "EVENT")]
    Event,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ScheduledTaskLog {
    pub id: PlatformUUID,
    #[serde(rename = "taskName")]
    pub task_name: String,
    #[serde(rename = "startTime")]
    pub start_time: i64,
    #[serde(rename = "endTime")]
    pub end_time: i64,
    pub status: TaskStatus,
    pub message: Option<String>,
    pub details: Option<std::collections::HashMap<String, String>>,
    pub progress: Double,
    pub logs: Vec<String>,
    #[serde(rename = "logTime")]
    pub log_time: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum TaskStatus {
    #[serde(rename = "SUCCESS")]
    Success,
    #[serde(rename = "FAILURE")]
    Failure,
    #[serde(rename = "RUNNING")]
    Running,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaskRunSummary {
    pub status: TaskStatus,
    #[serde(rename = "startTime")]
    pub start_time: i64,
    #[serde(rename = "endTime")]
    pub end_time: i64,
    pub message: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TaskHealthCheck {
    pub key: String,
    pub status: HealthStatus,
    #[serde(rename = "lastRunAt")]
    pub last_run_at: Option<i64>,
    #[serde(rename = "lastSuccessAt")]
    pub last_success_at: Option<i64>,
    pub message: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum HealthStatus {
    #[serde(rename = "OK")]
    Ok,
    #[serde(rename = "WARNING")]
    Warning,
    #[serde(rename = "ERROR")]
    Error,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AdminHealthReport {
    pub status: HealthStatus,
    pub backups: BackupHealth,
    pub tasks: Vec<TaskHealthCheck>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackupHealth {
    pub database: HealthCheck,
    #[serde(rename = "userPlaylists")]
    pub user_playlists: HealthCheck,
    pub listens: HealthCheck,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HealthCheck {
    pub status: HealthStatus,
    #[serde(rename = "lastRunAt")]
    pub last_run_at: Option<i64>,
    #[serde(rename = "lastSuccessAt")]
    pub last_success_at: Option<i64>,
    pub message: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaybackReport {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "positionMs")]
    pub position_ms: i64,
    #[serde(rename = "isPlaying")]
    pub is_playing: bool,
    #[serde(rename = "sentAt")]
    pub sent_at: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ScrobbleRequest {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    #[serde(rename = "listenedAt")]
    pub listened_at: Option<i64>,
    #[serde(rename = "msPlayed")]
    pub ms_played: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecentListens {
    #[serde(rename = "nowPlaying")]
    pub now_playing: Option<NowPlaying>,
    pub recent: Vec<ListenedSong>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NowPlaying {
    pub song: UserSong,
    #[serde(rename = "startedAt")]
    pub started_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenedArtist {
    pub artist: Artist,
    #[serde(rename = "lastListenedAt")]
    pub last_listened_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ListenedAlbum {
    pub album: Album,
    #[serde(rename = "lastListenedAt")]
    pub last_listened_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProxyInfo {
    pub host: String,
    #[serde(rename = "controlPort")]
    pub control_port: i32,
    pub ssl: bool,
    pub id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Session {
    pub id: PlatformUUID,
    #[serde(rename = "userAgent")]
    pub user_agent: String,
    #[serde(rename = "ipAddress")]
    pub ip_address: String,
    #[serde(rename = "lastActive")]
    pub last_active: i64,
    #[serde(rename = "isActive")]
    pub is_active: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub duration: String,
    #[serde(rename = "createdAt")]
    pub created_at: Option<PlatformDateTime>,
    #[serde(rename = "addedAt")]
    pub added_at: Option<PlatformDateTime>,
    #[serde(rename = "trackNumber")]
    pub track_number: Option<i32>,
    #[serde(rename = "discNumber")]
    pub disc_number: Option<i32>,
    pub images: Vec<IMetadataServiceImage>,
    pub genres: Vec<String>,
    #[serde(rename = "albumId")]
    pub album_id: Option<String>,
    #[serde(rename = "albumTitle")]
    pub album_title: Option<String>,
    pub isrc: Option<String>,
    pub explicit: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum SongTag {
    #[serde(rename = "Q_44_48")]
    Q4448,
    #[serde(rename = "Q_96")]
    Q96,
    #[serde(rename = "Q_192")]
    Q192,
    #[serde(rename = "B_16")]
    B16,
    #[serde(rename = "B_24")]
    B24,
    #[serde(rename = "HAS_LYRICS")]
    HasLyrics,
    #[serde(rename = "HAS_SYNCED_LYRICS")]
    HasSyncedLyrics,
    #[serde(rename = "HAS_WORD_SYNCED_LYRICS")]
    HasWordSyncedLyrics,
    #[serde(rename = "CUSTOM_UPLOAD")]
    CustomUpload,
    #[serde(rename = "HAS_MUSICBRAINZ_ID")]
    HasMusicbrainzId,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SongDownloadSize {
    #[serde(rename = "songId")]
    pub song_id: PlatformUUID,
    pub size: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SongExtendedMetadata {
    pub providers: Vec<ProviderEntry>,
    #[serde(rename = "audioData")]
    pub audio_data: Option<SongAudioData>,
    #[serde(rename = "insertedAt")]
    pub inserted_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SubsonicCredentialInfo {
    pub username: String,
    pub password: String,
    #[serde(rename = "createdAt")]
    pub created_at: i64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TimecodeTagInput {
    #[serde(rename = "type")]
    pub r#type: TimecodeTagType,
    pub text: String,
    #[serde(rename = "timestampMs")]
    pub timestamp_ms: i64,
    #[serde(rename = "endMs")]
    pub end_ms: Option<i64>,
    pub action: TimecodeTagAction,
    pub fade: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum UiContributionKind {
    #[serde(rename = "SLOT")]
    Slot,
    #[serde(rename = "PAGE")]
    Page,
    #[serde(rename = "HOME_CARD")]
    HomeCard,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiContributionInfo {
    pub id: String,
    pub source: String,
    pub kind: UiContributionKind,
    pub slot: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<UiIcon>,
    pub order: i32,
    pub live: bool,
    #[serde(rename = "cardSize")]
    pub card_size: UiCardSize,
    #[serde(rename = "requiresAdmin")]
    pub requires_admin: bool,
    #[serde(rename = "requiredCapabilities")]
    pub required_capabilities: Vec<UserCapability>,
    pub hooks: Vec<UiHookKind>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiIcon {
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum UiCardSize {
    #[serde(rename = "SMALL")]
    Small,
    #[serde(rename = "MEDIUM")]
    Medium,
    #[serde(rename = "LARGE")]
    Large,
    #[serde(rename = "WIDE")]
    Wide,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum UiHookKind {
    #[serde(rename = "SHARE_URL")]
    ShareUrl,
    #[serde(rename = "SHARE_TEXT")]
    ShareText,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiContext {
    #[serde(rename = "entityType")]
    pub entity_type: Option<UiEntityType>,
    #[serde(rename = "entityId")]
    pub entity_id: Option<PlatformUUID>,
    pub params: std::collections::HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum UiEntityType {
    #[serde(rename = "SONG")]
    Song,
    #[serde(rename = "ALBUM")]
    Album,
    #[serde(rename = "ARTIST")]
    Artist,
    #[serde(rename = "PLAYLIST")]
    Playlist,
    #[serde(rename = "USER")]
    User,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiSlotRender {
    pub slot: String,
    pub items: Vec<UiRender>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiRender {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    pub root: UiComponent,
    pub title: Option<String>,
    #[serde(rename = "schemaVersion")]
    pub schema_version: i32,
    pub revision: i64,
    pub toolbar: Vec<UiComponent>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiComponent {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiLiveUpdate {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiInvokePayload {
    pub values: std::collections::HashMap<String, UiValue>,
    pub context: UiContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiValue {
    pub text: Option<String>,
    pub number: Option<Double>,
    pub flag: Option<bool>,
    pub items: Option<Vec<UiValue>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiInvokeResult {
    pub status: UiInvokeStatus,
    pub message: Option<String>,
    #[serde(rename = "fieldErrors")]
    pub field_errors: std::collections::HashMap<String, String>,
    pub refresh: bool,
    pub next: Option<UiAction>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum UiInvokeStatus {
    #[serde(rename = "OK")]
    Ok,
    #[serde(rename = "VALIDATION_ERROR")]
    ValidationError,
    #[serde(rename = "ERROR")]
    Error,
    #[serde(rename = "UNAUTHORIZED")]
    Unauthorized,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiAction {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiOption {
    pub value: String,
    pub label: String,
    pub icon: Option<UiIcon>,
    pub image: Option<UiImageRef>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiImageRef {
    #[serde(rename = "imageId")]
    pub image_id: PlatformUUID,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
    pub rounded: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiHookEvent {
    pub kind: UiHookKind,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiHookHandler {
    pub id: String,
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    pub source: String,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<UiIcon>,
    pub action: UiAction,
    #[serde(rename = "confirmText")]
    pub confirm_text: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiHookHandlerInfo {
    pub id: String,
    pub source: String,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<UiIcon>,
    pub kinds: Vec<UiHookKind>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IntakeItem {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiIntakeResult {
    pub status: UiIntakeStatus,
    pub message: Option<String>,
    pub accepted: i32,
    pub rejected: Vec<IntakeItem>,
    pub handlers: Vec<UiHookHandler>,
    pub next: Option<UiAction>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum UiIntakeStatus {
    #[serde(rename = "OK")]
    Ok,
    #[serde(rename = "NEEDS_CHOICE")]
    NeedsChoice,
    #[serde(rename = "UNHANDLED")]
    Unhandled,
    #[serde(rename = "UNAUTHORIZED")]
    Unauthorized,
    #[serde(rename = "ERROR")]
    Error,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiHomeLayout {
    pub cards: Vec<UiHomeCard>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UiHomeCard {
    #[serde(rename = "contributionId")]
    pub contribution_id: String,
    pub pinned: bool,
    pub position: i32,
    pub size: UiCardSize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserPlaylistBackup {
    #[serde(rename = "userId")]
    pub user_id: PlatformUUID,
    pub playlists: Vec<UserPlaylist>,
    pub images: Option<Vec<BackupImage>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackupImage {
    pub image: Image,
    pub data: serde_bytes::ByteBuf,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InsertablePlaylist {
    pub name: String,
    pub description: String,
    #[serde(rename = "songPaths")]
    pub song_paths: Vec<String>,
    #[serde(rename = "imageHash")]
    pub image_hash: Option<String>,
    pub origin: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ArtistPlaylistSortStrategy {
    #[serde(rename = "MB_RELEASE_DATE")]
    MbReleaseDate,
    #[serde(rename = "MB_RELEASE_DATE_ASC")]
    MbReleaseDateAsc,
    #[serde(rename = "SHUFFLED")]
    Shuffled,
    #[serde(rename = "ALBUM_ORDER")]
    AlbumOrder,
    #[serde(rename = "BY_GENRE")]
    ByGenre,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserProfile {
    pub id: PlatformUUID,
    pub username: String,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    #[serde(rename = "profileImageId")]
    pub profile_image_id: Option<PlatformUUID>,
    #[serde(rename = "blurHash")]
    pub blur_hash: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthenticationRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LogLine {
    #[serde(rename = "queueEntry")]
    pub queue_entry: ImportQueueEntry,
    pub line: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImportQueueEntry {
    #[serde(rename = "type")]
    pub r#type: Option<Type>,
    #[serde(rename = "maxRetries")]
    pub max_retries: i32,
    #[serde(rename = "byUser")]
    pub by_user: Option<PlatformUUID>,
    pub importer: Option<ImportBackend>,
    #[serde(skip)]
    pub callback: SuspendFunction0,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Type {
    #[serde(rename = "MIX")]
    Mix,
    #[serde(rename = "SONG")]
    Song,
    #[serde(rename = "ALBUM")]
    Album,
    #[serde(rename = "PLAYLIST")]
    Playlist,
    #[serde(rename = "ARTIST")]
    Artist,
    #[serde(rename = "VIDEO")]
    Video,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImportBackend {
    pub id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FinishedImportQueueEntry {
    #[serde(rename = "importQueueEntry")]
    pub import_queue_entry: ImportQueueEntry,
    pub result: ProcessExecutionResult,
    pub logs: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProcessExecutionResult {
    #[serde(rename = "exitCode")]
    pub exit_code: i32,
    #[serde(rename = "fullOutput")]
    pub full_output: String,
    pub error: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum ImporterCapability {
    #[serde(rename = "IMPORT_SONG")]
    ImportSong,
    #[serde(rename = "IMPORT_ALBUM")]
    ImportAlbum,
    #[serde(rename = "IMPORT_ARTIST")]
    ImportArtist,
    #[serde(rename = "IMPORT_PLAYLIST")]
    ImportPlaylist,
    #[serde(rename = "IMPORT_VIDEO")]
    ImportVideo,
    #[serde(rename = "IMPORT_MIX")]
    ImportMix,
    #[serde(rename = "CREDENTIALS")]
    Credentials,
    #[serde(rename = "LOGIN")]
    Login,
    #[serde(rename = "FAVORITES")]
    Favorites,
    #[serde(rename = "SEARCH")]
    Search,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImporterCredentials {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImportSong {
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub cover: std::collections::HashMap<i32, String>,
    pub explicit: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImportAlbum {
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub cover: std::collections::HashMap<i32, String>,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<PlatformDateTime>,
    #[serde(rename = "trackCount")]
    pub track_count: Option<i32>,
    pub explicit: Option<bool>,
    #[serde(rename = "albumType")]
    pub album_type: Option<String>,
    pub upc: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Feature {
    #[serde(rename = "SEARCH_ARTISTS")]
    SearchArtists,
    #[serde(rename = "SEARCH_TRACKS")]
    SearchTracks,
    #[serde(rename = "SEARCH_ALBUMS")]
    SearchAlbums,
    #[serde(rename = "GET_ALBUM_ID_BY_TRACK_ID")]
    GetAlbumIdByTrackId,
    #[serde(rename = "GET_IMAGE_URL_BY_ALBUM_ID")]
    GetImageUrlByAlbumId,
    #[serde(rename = "GET_ARTIST_BY_MBID")]
    GetArtistByMbid,
    #[serde(rename = "GET_ALBUM_BY_MBID")]
    GetAlbumByMbid,
    #[serde(rename = "GET_TRACK_BY_MBID")]
    GetTrackByMbid,
    #[serde(rename = "GET_IMAGE_URL_BY_ARTIST_MBID")]
    GetImageUrlByArtistMbid,
    #[serde(rename = "GET_IMAGE_URL_BY_ALBUM_MBID")]
    GetImageUrlByAlbumMbid,
    #[serde(rename = "GET_IMAGE_URL_BY_TRACK_MBID")]
    GetImageUrlByTrackMbid,
    #[serde(rename = "GET_IMAGE_URLS_BY_ALBUM_IDS")]
    GetImageUrlsByAlbumIds,
    #[serde(rename = "GET_IMAGE_URL_BY_IMAGE_ID")]
    GetImageUrlByImageId,
    #[serde(rename = "GET_TRACK_BY_ID")]
    GetTrackById,
    #[serde(rename = "GET_TRACK_BY_ISRC")]
    GetTrackByIsrc,
    #[serde(rename = "GET_TRACKS_BY_IDS")]
    GetTracksByIds,
    #[serde(rename = "GET_ALBUMS_BY_IDS")]
    GetAlbumsByIds,
    #[serde(rename = "GET_ALBUM_BY_BARCODE")]
    GetAlbumByBarcode,
    #[serde(rename = "ALBUM_EXISTS_BY_ID")]
    AlbumExistsById,
    #[serde(rename = "GET_ARTISTS_BY_IDS")]
    GetArtistsByIds,
    #[serde(rename = "GET_ALBUM_TRACKS")]
    GetAlbumTracks,
    #[serde(rename = "GET_ARTIST_TRACKS")]
    GetArtistTracks,
    #[serde(rename = "GET_PLAYLISTS_BY_IDS")]
    GetPlaylistsByIds,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceArtist {
    pub id: String,
    pub name: String,
    pub popularity: Float,
    pub url: Option<String>,
    pub images: Vec<IMetadataServiceImage>,
    pub biography: Option<String>,
    pub styles: Vec<String>,
    pub genres: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IMetadataServiceAlbum {
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub duration: String,
    #[serde(rename = "trackCount")]
    pub track_count: i32,
    #[serde(rename = "discCount")]
    pub disc_count: i32,
    #[serde(rename = "releaseDate")]
    pub release_date: Option<PlatformDateTime>,
    pub images: Vec<IMetadataServiceImage>,
    pub genres: Vec<String>,
    #[serde(rename = "additionalTitles")]
    pub additional_titles: Vec<String>,
    pub barcode: Option<String>,
    pub explicit: Option<bool>,
    #[serde(rename = "albumType")]
    pub album_type: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzRecording {
    pub id: PlatformUUID,
    pub title: Option<String>,
    #[serde(rename = "artistCredit")]
    pub artist_credit: Option<Vec<MusicBrainzArtistCredit>>,
    pub releases: Option<Vec<MusicBrainzRelease>>,
    pub relations: Option<Vec<MusicBrainzRelation>>,
    pub isrcs: Option<Vec<String>>,
    pub length: Option<i64>,
    pub tags: Option<Vec<MusicBrainzTag>>,
    pub genres: Option<Vec<MusicBrainzGenre>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzArtistCredit {
    pub name: Option<String>,
    pub joinphrase: Option<String>,
    pub artist: Option<MusicBrainzArtist>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzRelease {
    pub id: PlatformUUID,
    pub title: Option<String>,
    pub status: Option<String>,
    pub quality: Option<String>,
    pub barcode: Option<String>,
    pub country: Option<String>,
    pub date: Option<String>,
    pub disambiguation: Option<String>,
    #[serde(rename = "releaseGroup")]
    pub release_group: Option<MusicBrainzReleaseGroup>,
    pub relations: Option<Vec<MusicBrainzRelation>>,
    pub tags: Option<Vec<MusicBrainzTag>>,
    pub genres: Option<Vec<MusicBrainzGenre>>,
    #[serde(rename = "artistCredit")]
    pub artist_credit: Option<Vec<MusicBrainzArtistCredit>>,
    pub media: Option<Vec<MusicBrainzMedia>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzMedia {
    pub format: Option<String>,
    #[serde(rename = "trackCount")]
    pub track_count: Option<i32>,
    pub tracks: Option<Vec<MusicBrainzTrack>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MusicBrainzTrack {
    pub id: PlatformUUID,
    pub position: Option<i32>,
    pub number: Option<String>,
    pub title: Option<String>,
    pub recording: Option<MusicBrainzRecording>,
}

pub trait IIndexer {
    fn start(&self, ) -> RpcStream<String>;
    fn index_paths(&self, paths: Vec<String>) -> RpcStream<String>;
}

pub trait IAlbumService {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_music_brainz_id<'life0, 'async_trait>(&'life0 self, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_music_brainz_ids<'life0, 'async_trait>(&'life0 self, mb_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Option<Album>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_original_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PrefixedId>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_original_urls<'life0, 'async_trait>(&'life0 self, urls: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Option<Album>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn versions<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_version_group<'life0, 'async_trait>(&'life0 self, version_group_id: PlatformUUID, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_name<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, name: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn ranked_search<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_albums<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, explicit: Option<bool>) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_color<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, color: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn update_album<'life0, 'async_trait>(&'life0 self, album: Album) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete_albums<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn fetch_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, music_brainz_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_artist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, artist_id: PlatformUUID, singles: bool, explicit: Option<bool>) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn extended_metadata<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<AlbumExtendedMetadata>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IAnimatedImageService {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<AnimatedImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_hash<'life0, 'async_trait>(&'life0 self, hash: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<AnimatedImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_cover_hashes<'life0, 'async_trait>(&'life0 self, hashes: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_animated_image_data<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<serde_bytes::ByteBuf>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_animated_image<'life0, 'async_trait>(&'life0 self, bytes: serde_bytes::ByteBuf, origin: String) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_batch<'life0, 'async_trait>(&'life0 self, images: Vec<InsertableAnimatedImage>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IApiKeyService {
    fn create_api_key<'life0, 'async_trait>(&'life0 self, label: String, scopes: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<String, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_api_key_string<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_available_scopes<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ApiKeyScopeInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_api_permissions<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ApiServicePermissions>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_api_keys<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ApiKeyInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn revoke_api_key<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IArtistService {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_music_brainz_id<'life0, 'async_trait>(&'life0 self, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn ranked_search<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_group<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, artist_ids: Option<Vec<PlatformUUID>>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_group<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, group_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn merge_artists<'life0, 'async_trait>(&'life0 self, merge_artists: MergeArtists) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn split_artist<'life0, 'async_trait>(&'life0 self, split_artist: SplitArtist) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_artists<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_color<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, color: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_artist<'life0, 'async_trait>(&'life0 self, name: String, is_group: bool, about: String, music_brainz_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Artist, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_artist_on_music_brainz<'life0, 'async_trait>(&'life0 self, query: String, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<MusicBrainzArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn fetch_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, music_brainz_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_artist_images<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, query: String, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_artist_image_by_url<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, url: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn artists_without_music_brainz_id(&self, ) -> RpcStream<Artist>;
    fn artist_ids_without_music_brainz_id(&self, ) -> RpcStream<PlatformUUID>;
    fn top_songs<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID, limit: i32, order: ArtistTopSongOrder) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ArtistTopSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn aliases<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ArtistAlias>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn add_alias<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID, name: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn remove_alias<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID, name: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IAudioAnalysisService {
    fn get_audio_data<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SongAudioData>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_audio_timeline<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SongAudioTimeline>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn analyze_song<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IAuthService {
    fn authenticate<'life0, 'async_trait>(&'life0 self, username: String, password: String) -> Pin<Box<dyn std::future::Future<Output = Result<AuthenticationResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn refresh_token<'life0, 'async_trait>(&'life0 self, refresh_token: String) -> Pin<Box<dyn std::future::Future<Output = Result<AuthenticationResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_device_session<'life0, 'async_trait>(&'life0 self, user_agent: String) -> Pin<Box<dyn std::future::Future<Output = Result<AuthenticationResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_login_options<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<LoginOptions, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn start_oidc_login<'life0, 'async_trait>(&'life0 self, request: OidcLoginRequest) -> Pin<Box<dyn std::future::Future<Output = Result<OidcLoginStart, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn finish_oidc_login<'life0, 'async_trait>(&'life0 self, completion: OidcLoginCompletion) -> Pin<Box<dyn std::future::Future<Output = Result<AuthenticationResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IBackupService {
    fn list_backups<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<BackupInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn load_backup<'life0, 'async_trait>(&'life0 self, file_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete_backup<'life0, 'async_trait>(&'life0 self, file_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_backup<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<BackupResult>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IChangeService {
    fn observe_changes(&self, ) -> RpcStream<Change>;
}

pub trait IChartService {
    fn apple_chart<'life0, 'async_trait>(&'life0 self, country: String, kind: AppleChartKind, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<AppleChart, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IClientRequestService {
    fn observe_requests(&self, ) -> RpcStream<ClientRequest>;
    fn connect(&self, description: ClientDescription) -> RpcStream<ClientRequest>;
    fn complete<'life0, 'async_trait>(&'life0 self, request_id: PlatformUUID, status: ClientRequestStatus) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_online_devices<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<OnlineDevice>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IClientSettingsService {
    fn get_settings<'life0, 'async_trait>(&'life0 self, scope: ClientSettingScope, device: Option<String>, include_deleted: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ClientSetting>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_snapshot<'life0, 'async_trait>(&'life0 self, device_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<ClientSettingsSnapshot, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_changes<'life0, 'async_trait>(&'life0 self, scope: ClientSettingScope, since_version: i64, device: Option<String>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<ClientSettingsChanges, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_settings<'life0, 'async_trait>(&'life0 self, entries: Vec<ClientSettingWrite>, scope: ClientSettingScope, device: Option<String>, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<ClientSettingsWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_history<'life0, 'async_trait>(&'life0 self, scope: ClientSettingScope, key: String, device: Option<String>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ClientSetting>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn restore<'life0, 'async_trait>(&'life0 self, scope: ClientSettingScope, key: String, version: i64, device: Option<String>, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<ClientSettingsWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_settings(&self, ) -> RpcStream<ClientSettingsChange>;
    fn get_devices<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ClientDevice>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn register_device<'life0, 'async_trait>(&'life0 self, device_id: String, name: String, platform: String) -> Pin<Box<dyn std::future::Future<Output = Result<ClientDevice, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete_device<'life0, 'async_trait>(&'life0 self, device_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait ICollectionService {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MediaCollection>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_collections<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<MediaCollection>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_collection<'life0, 'async_trait>(&'life0 self, collection: InsertableCollection) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn update_collection<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, collection: InsertableCollection) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn add_item<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, item_type: CollectionItemType, item_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn remove_item<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, item_type: CollectionItemType, item_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_collection_image<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, image_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn ranked_search<'life0, 'async_trait>(&'life0 self, collection_id: PlatformUUID, query: String, explicit: bool, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<CollectionSearchResults, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn song_ids(&self, collection_id: PlatformUUID) -> RpcStream<PlatformUUID>;
    fn album_ids(&self, collection_id: PlatformUUID) -> RpcStream<PlatformUUID>;
    fn artist_ids(&self, collection_id: PlatformUUID) -> RpcStream<PlatformUUID>;
    fn playlist_ids(&self, collection_id: PlatformUUID) -> RpcStream<PlatformUUID>;
}

pub trait ICoverGenerationService {
    fn options<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<CoverGenerationOptions, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn cover_info<'life0, 'async_trait>(&'life0 self, target: CoverTarget) -> Pin<Box<dyn std::future::Future<Output = Result<CoverInfo, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn preview_cover_image<'life0, 'async_trait>(&'life0 self, target: CoverTarget, params: CoverGenerationParams) -> Pin<Box<dyn std::future::Future<Output = Result<serde_bytes::ByteBuf, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn apply_cover<'life0, 'async_trait>(&'life0 self, target: CoverTarget, params: CoverGenerationParams) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn reset_cover<'life0, 'async_trait>(&'life0 self, target: CoverTarget) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn generate_missing<'life0, 'async_trait>(&'life0 self, params: CoverGenerationParams) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait ICustomAudioService {
    fn upload_custom_audio<'life0, 'async_trait>(&'life0 self, file_data: serde_bytes::ByteBuf, file_name: String, metadata: Option<CustomMetadata>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IDbManagementService {
    fn export_data<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<serde_bytes::ByteBuf, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn import_data<'life0, 'async_trait>(&'life0 self, data: serde_bytes::ByteBuf) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IDiscoveryService {
    fn create_song_mosaic<'life0, 'async_trait>(&'life0 self, image: serde_bytes::ByteBuf, width: i32, height: i32, page: i32, page_size: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_album_mosaic<'life0, 'async_trait>(&'life0 self, image: serde_bytes::ByteBuf, width: i32, height: i32, page: i32, page_size: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_similar_songs<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_similar_songs_by_playlist<'life0, 'async_trait>(&'life0 self, playlist_id: PlatformUUID, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_similar_songs_by_bpm<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_similar_songs_by_energy<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_similar_songs_by_mood<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_songs_by_same_composers<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_songs_by_same_lyricists<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_songs_by_same_producers<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IEntityChangeService {
    fn get_window<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<EntityChangeWindow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_changes(&self, since: i64) -> RpcStream<EntityChange>;
    fn by_artist(&self, artist_id: PlatformUUID, since: i64) -> RpcStream<EntityChange>;
    fn by_album(&self, album_id: PlatformUUID, since: i64) -> RpcStream<EntityChange>;
    fn by_playlist(&self, playlist_id: PlatformUUID, since: i64) -> RpcStream<EntityChange>;
    fn by_collection(&self, collection_id: PlatformUUID, since: i64) -> RpcStream<EntityChange>;
    fn deleted_since(&self, entity_type: EntityType, since: i64) -> RpcStream<EntityChange>;
}

pub trait IFavSyncService {
    fn get_latest_fav_sync<'life0, 'async_trait>(&'life0 self, service: SyncServiceType) -> Pin<Box<dyn std::future::Future<Output = Result<Option<FavSync>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn insert_fav_sync<'life0, 'async_trait>(&'life0 self, service: SyncServiceType, synced_at: PlatformDate) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IFriendQuizService {
    fn quiz_availability<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<QuizAvailability, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn estimate_quiz<'life0, 'async_trait>(&'life0 self, question_types: Vec<QuizQuestionType>, clip_seconds: i32) -> Pin<Box<dyn std::future::Future<Output = Result<QuizEstimate, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_quiz(&self, request: CreateQuizRequest) -> RpcStream<QuizBuildProgress>;
    fn list_quizzes<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<QuizSummary>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_quiz_link<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<QuizLink>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_quiz<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<QuizDetails>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn mark_results_seen<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn end_quiz<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete_quiz<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IHandshakeService {
    fn handshake<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<HandshakeResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IHueService {
    fn discover_bridges<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueBridgeCandidate>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_bridges<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueBridgeInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn start_pairing(&self, ip: String) -> RpcStream<HuePairingStatus>;
    fn remove_bridge<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_targets<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueTarget>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_scenes<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueScene>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_links<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueUserLink>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_link<'life0, 'async_trait>(&'life0 self, link: HueUserLink) -> Pin<Box<dyn std::future::Future<Output = Result<HueUserLink, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn remove_link<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn test<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID, targets: Vec<HueTarget>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn status<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<HueStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IImageService {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Image>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_hash<'life0, 'async_trait>(&'life0 self, hash: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Image>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_cover_hashes<'life0, 'async_trait>(&'life0 self, hashes: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_image_data<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Option<serde_bytes::ByteBuf>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_image<'life0, 'async_trait>(&'life0 self, bytes: serde_bytes::ByteBuf, origin: String) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_batch<'life0, 'async_trait>(&'life0 self, images: Vec<InsertableImage>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn move_images<'life0, 'async_trait>(&'life0 self, old_path: String, new_path: String) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn generate_mosaic_image(&self, image: serde_bytes::ByteBuf, width: i32, height: i32, result_size: i32) -> RpcStream<MosaicGenerationResponse>;
}

pub trait IListenBackupService {
    fn get_state<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupState, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_state(&self, ) -> RpcStream<ListenBackupState>;
    fn update_config<'life0, 'async_trait>(&'life0 self, config: ListenBackupConfig) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupState, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn test_connection<'life0, 'async_trait>(&'life0 self, config: Option<ListenBackupConfig>) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupConnectionTest, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn sync_now<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupState, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn reset_cursor<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupState, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_remote_servers<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ListenBackupRemoteServer>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn restore<'life0, 'async_trait>(&'life0 self, source_server_id: Option<PlatformUUID>, unknown_user_target: Option<PlatformUUID>, adopt_server_id: bool) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupRestoreResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IListenBrainzService {
    fn link<'life0, 'async_trait>(&'life0 self, username: String, token: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBrainzStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn unlink<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_status<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<ListenBrainzStatus>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn sync_now<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBrainzStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn recent_listens<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ListenedSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IListeningStatsService {
    fn get_stats<'life0, 'async_trait>(&'life0 self, range: StatsRange, timezone: String, top_limit: i32, top_order: TopOrder) -> Pin<Box<dyn std::future::Future<Output = Result<ListeningStats, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_stats_for_period<'life0, 'async_trait>(&'life0 self, period: StatsPeriod, timezone: String, top_limit: i32, top_order: TopOrder) -> Pin<Box<dyn std::future::Future<Output = Result<ListeningStats, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_top_songs<'life0, 'async_trait>(&'life0 self, range: StatsRange, timezone: String, limit: i32, order: TopOrder) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn link_unmatched_track<'life0, 'async_trait>(&'life0 self, request: LinkUnmatchedTrackRequest) -> Pin<Box<dyn std::future::Future<Output = Result<LinkUnmatchedTrackResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_unmatched_listen_groups<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UnmatchedListenGroup>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_linked_listen_groups<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<LinkedListenGroup>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn relink_song<'life0, 'async_trait>(&'life0 self, from_song_id: PlatformUUID, to_song_id: PlatformUUID, groups: Option<Vec<LinkedListenGroupKey>>) -> Pin<Box<dyn std::future::Future<Output = Result<LinkUnmatchedTrackResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait ILyricsCandidateService {
    fn get_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, candidate_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<LyricsCandidate>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_lyrics_info<'life0, 'async_trait>(&'life0 self, song_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<PlatformUUID, SongLyricsInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn find_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, providers: Option<Vec<String>>, refresh: bool) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn find_lyrics_by_query<'life0, 'async_trait>(&'life0 self, title: String, artist: String, album: Option<String>, duration_ms: Option<i64>, providers: Option<Vec<String>>) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_lyrics_candidates<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, include_content: bool) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_lyrics_candidate<'life0, 'async_trait>(&'life0 self, candidate_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<LyricsCandidate>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_synced_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, lyrics: Option<SyncedLyrics>) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn import_synced_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, file: LyricsImport) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_preferred_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, candidate_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_lyrics_providers<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<LyricsProviderInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn stream_lyrics(&self, song_id: PlatformUUID, providers: Option<Vec<String>>) -> RpcStream<LyricsCandidate>;
}

pub trait ILyricsSearch {
    fn search_lyrics<'life0, 'async_trait>(&'life0 self, artist: String, title: String, synced_only: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait ILyricsService {
    fn get_synced_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SyncedLyrics>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn transcribe_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, lyrics: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SyncedLyrics>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn start_sync_worker<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IMirrorService {
    fn get_server_paths<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<RemoteServerPaths, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_songs(&self, ) -> RpcStream<Song>;
    fn get_artists(&self, ) -> RpcStream<Artist>;
    fn get_artist_aliases(&self, ) -> RpcStream<ArtistAlias>;
    fn get_artist_split_aliases(&self, ) -> RpcStream<ArtistSplitAlias>;
    fn get_albums(&self, ) -> RpcStream<Album>;
    fn get_playlists(&self, ) -> RpcStream<Playlist>;
    fn get_user_playlists(&self, ) -> RpcStream<UserPlaylist>;
    fn get_image_metadata(&self, ) -> RpcStream<Image>;
    fn get_song_data(&self, song_id: PlatformUUID, quality: i32, chunk_size: i32, force: bool) -> RpcStream<serde_bytes::ByteBuf>;
    fn get_users(&self, ) -> RpcStream<User>;
    fn get_user_password_hashes(&self, ) -> RpcStream<UserPasswordHash>;
    fn get_songs_by_playlist(&self, playlist_id: PlatformUUID) -> RpcStream<Song>;
    fn get_songs_by_user_playlist(&self, playlist_id: PlatformUUID) -> RpcStream<Song>;
    fn get_liked_songs(&self, user_id: PlatformUUID) -> RpcStream<Song>;
}

pub trait IPlaybackService {
    fn get_playback_state<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PlaybackState>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_playback_state<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID, state: PlaybackState) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_playback_state(&self, session_id: PlatformUUID) -> RpcStream<PlaybackState>;
}

pub trait IPlaylistService {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_id_full<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<(String, Vec<PlaylistEntry>)>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_name<'life0, 'async_trait>(&'life0 self, name: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn ranked_search<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_playlists<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IPodcastService {
    fn subscribe<'life0, 'async_trait>(&'life0 self, feed_url: String) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastShow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn subscribe_to_show<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastShow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn unsubscribe<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_subscriptions<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastShow>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn browse_shows<'life0, 'async_trait>(&'life0 self, query: String, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastShow>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_index<'life0, 'async_trait>(&'life0 self, query: String, limit: i32, indexes: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastIndexResult>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_indexes<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastIndexInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_show<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PodcastShow>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_episodes<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID, page: i32, page_size: i32, newest_first: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_episode<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_episodes_by_ids<'life0, 'async_trait>(&'life0 self, episode_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_episode_window<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID, older: i32, newer: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_episodes<'life0, 'async_trait>(&'life0 self, query: String, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_latest_episodes<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_in_progress<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_last_played<'life0, 'async_trait>(&'life0 self, include_completed: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn report_playback<'life0, 'async_trait>(&'life0 self, report: EpisodePlaybackReport) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastEpisodeProgress, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_played<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID, played: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastEpisodeProgress, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_progress(&self, ) -> RpcStream<PodcastEpisodeProgress>;
    fn refresh_show<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastShow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn update_show_settings<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID, settings: PodcastShowSettings) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastShow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn import_episode<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastEpisode, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn remove_import<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastEpisode, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete_show<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn scan_local<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastScanResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn stream_episode(&self, episode_id: PlatformUUID, offset: i64, chunk_size: i32) -> RpcStream<serde_bytes::ByteBuf>;
    fn get_stream_size<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_transcripts<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastTranscript>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_transcript<'life0, 'async_trait>(&'life0 self, transcript_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PodcastTranscriptContent>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IQueueService {
    fn get_queue_info<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<QueueInfo, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_queue<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, include_songs: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<QueueItem>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_queue(&self, ) -> RpcStream<QueueInfo>;
    fn begin_upload<'life0, 'async_trait>(&'life0 self, base_version: i64, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueUploadStart, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn upload_page<'life0, 'async_trait>(&'life0 self, upload_id: PlatformUUID, items: Vec<QueueItem>) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn commit_upload<'life0, 'async_trait>(&'life0 self, upload_id: PlatformUUID, meta: QueueMeta, request_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn cancel_upload<'life0, 'async_trait>(&'life0 self, upload_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn insert<'life0, 'async_trait>(&'life0 self, base_version: i64, position: i32, items: Vec<QueueItem>, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn remove<'life0, 'async_trait>(&'life0 self, base_version: i64, queue_ids: Vec<i64>, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn move<'life0, 'async_trait>(&'life0 self, base_version: i64, queue_id: i64, to_position: i32, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_current_index<'life0, 'async_trait>(&'life0 self, base_version: i64, current_index: i32, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_modes<'life0, 'async_trait>(&'life0 self, base_version: i64, shuffle_mode: bool, repeat_mode: RepeatMode, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_sync_enabled<'life0, 'async_trait>(&'life0 self, enabled: bool, device_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn ack_synced<'life0, 'async_trait>(&'life0 self, version: i64) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_sync_devices<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<QueueSyncDevice>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn request_upload_from<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<ClientRequestStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IRadioChannelService {
    fn list_channels<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<RadioChannel>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_channel<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<RadioChannel>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn ranked_search<'life0, 'async_trait>(&'life0 self, channel_id: PlatformUUID, query: String, explicit: bool, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<RadioChannelSearchResults, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn start_channel<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_channel<'life0, 'async_trait>(&'life0 self, channel: InsertableRadioChannel) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn update_channel<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, channel: InsertableRadioChannel) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete_channel<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_channel_image<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, bytes: serde_bytes::ByteBuf) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn add_channel_item<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, r#type: RadioChannelItemType, item_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn remove_channel_item<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, r#type: RadioChannelItemType, item_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IRadioService {
    fn create_radio_session<'life0, 'async_trait>(&'life0 self, r#type: RadioType, seed: Option<RadioSeed>) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_radio(&self, session_id: PlatformUUID) -> RpcStream<PlatformUUID>;
}

pub trait IRecommendationService {
    fn get_similar_songs<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_mix<'life0, 'async_trait>(&'life0 self, window: RecommendationWindow, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_super_like_mix<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_mood_playlist<'life0, 'async_trait>(&'life0 self, mood: String, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_moods<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<MoodSummary>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IReleaseService {
    fn follow_artist<'life0, 'async_trait>(&'life0 self, music_brainz_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn unfollow_artist<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn unfollow_artist_by_music_brainz_id<'life0, 'async_trait>(&'life0 self, music_brainz_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_followed_artists<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<FollowedArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_recent_releases<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<RecentRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_artist_recent_releases<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID, page: i32, page_size: i32, include_hidden: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<RecentRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_recent_releases_by_music_brainz_id<'life0, 'async_trait>(&'life0 self, music_brainz_id: PlatformUUID, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<RecentRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_release_image<'life0, 'async_trait>(&'life0 self, release_id: PlatformUUID, size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Option<serde_bytes::ByteBuf>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn refresh_recent_release<'life0, 'async_trait>(&'life0 self, release_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_release_hidden<'life0, 'async_trait>(&'life0 self, release_id: PlatformUUID, hidden: bool, include_related: bool) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn confirm_release<'life0, 'async_trait>(&'life0 self, release_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<RecentRelease, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IRemoteControlService {
    fn report_status<'life0, 'async_trait>(&'life0 self, status: RemotePlaybackStatus) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_status<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<RemotePlaybackStatus>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_status(&self, session_id: PlatformUUID) -> RpcStream<RemotePlaybackStatus>;
    fn send_command<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID, command: PlaybackCommand) -> Pin<Box<dyn std::future::Future<Output = Result<ClientRequestStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IRemoteMirrorService {
    fn get_remote_stats<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<ServerStats, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn start_mirror<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn stop_mirror<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn reset_mirror<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_active_mirror_progress(&self, ) -> RpcStream<MirrorProgress>;
    fn get_remote_users<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_remote_playlists<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_remote_user_playlists<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_proxy_instances<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ProxyInstanceInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_remote_image_data<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig, image_id: PlatformUUID, size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Option<serde_bytes::ByteBuf>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IRpcMetricsService {
    fn lifetime_totals<'life0, 'async_trait>(&'life0 self, limit: i32, username: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<RpcCallTotal>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn time_series<'life0, 'async_trait>(&'life0 self, service: String, method: String, since_millis: i64) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<RpcCallStat>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn recent_events<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<RpcCallEvent>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IScheduledTaskConfigurationService {
    fn get_configurations<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<TaskConfiguration>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn update_configuration<'life0, 'async_trait>(&'life0 self, configuration: TaskConfiguration) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_configurations(&self, ) -> RpcStream<Vec<TaskConfiguration>>;
    fn trigger_task<'life0, 'async_trait>(&'life0 self, key: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_task_overview<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<TaskOverview>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_task_overview(&self, ) -> RpcStream<Vec<TaskOverview>>;
    fn cancel_task<'life0, 'async_trait>(&'life0 self, key: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IScheduledTaskLogService {
    fn get_grouped_logs<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Vec<ScheduledTaskLog>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn observe_grouped_logs(&self, ) -> RpcStream<std::collections::HashMap<String, Vec<ScheduledTaskLog>>>;
    fn get_health_report<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<AdminHealthReport, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IScrobbleService {
    fn now_playing<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn report_playback<'life0, 'async_trait>(&'life0 self, report: PlaybackReport) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn clear_now_playing<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn listened<'life0, 'async_trait>(&'life0 self, request: ScrobbleRequest) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn recent_listens<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<RecentListens, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn recent_artists<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ListenedArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn recent_albums<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ListenedAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IServerStatsService {
    fn get_stats<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ServerStats, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn health<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_proxy_info<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<ProxyInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait ISessionService {
    fn deactivate_session<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_sessions<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Session>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait ISongService {
    fn set_like_level<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, level: LikeLevel) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_lyrics<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, lyrics: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_artists<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, artist_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn update_song<'life0, 'async_trait>(&'life0 self, song: Song) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, music_brainz_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn fetch_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_music_brainz_id<'life0, 'async_trait>(&'life0 self, music_brainz_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_title<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, title: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_artist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, artist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn liked_by_artist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, artist_id: PlatformUUID, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_album<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, album_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_playlist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, playlist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_user_playlist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, playlist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_original_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PrefixedId>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_original_urls<'life0, 'async_trait>(&'life0 self, urls: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Option<UserSong>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_original_tracks<'life0, 'async_trait>(&'life0 self, tracks: Vec<Track>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn liked_songs<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn super_liked_songs<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn export_favourites_as_csv<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<String, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_songs<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, explicit: bool, tags: Vec<SongTag>, exclude_tags: Vec<SongTag>, title_tags: Vec<TitleTagKind>, exclude_title_tags: Vec<TitleTagKind>) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_color<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, color: i32, range: i32, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete_songs<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn ranked_search<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String, explicit: bool, liked: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_by_lyrics<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn stream_song(&self, id: PlatformUUID, offset: i64, chunk_size: i32) -> RpcStream<serde_bytes::ByteBuf>;
    fn download_song(&self, id: PlatformUUID, quality: i32, offset: i64, chunk_size: i32, force: bool, format: AudioFormat) -> RpcStream<serde_bytes::ByteBuf>;
    fn get_stream_size<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn stream_song_atmos(&self, id: PlatformUUID, offset: i64, chunk_size: i32) -> RpcStream<serde_bytes::ByteBuf>;
    fn get_atmos_stream_size<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_download_size<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, quality: i32, force: bool, format: AudioFormat) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_download_sizes<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>, quality: i32, format: AudioFormat) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<SongDownloadSize>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_song_ids(&self, explicit: bool, tags: Vec<SongTag>, exclude_tags: Vec<SongTag>, title_tags: Vec<TitleTagKind>, exclude_title_tags: Vec<TitleTagKind>) -> RpcStream<PlatformUUID>;
    fn liked_song_ids(&self, explicit: bool) -> RpcStream<PlatformUUID>;
    fn super_liked_song_ids(&self, explicit: bool) -> RpcStream<PlatformUUID>;
    fn song_ids_by_artist(&self, artist_id: PlatformUUID) -> RpcStream<PlatformUUID>;
    fn song_ids_by_album(&self, album_id: PlatformUUID) -> RpcStream<PlatformUUID>;
    fn song_ids_by_playlist(&self, playlist_id: PlatformUUID) -> RpcStream<PlatformUUID>;
    fn song_ids_by_user_playlist(&self, playlist_id: PlatformUUID) -> RpcStream<PlatformUUID>;
    fn move_songs<'life0, 'async_trait>(&'life0 self, old_path: String, new_path: String, original_id_prefix: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn extended_metadata<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SongExtendedMetadata>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IStorageService {
    fn get_total_storage<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait ISubsonicCredentialService {
    fn get_subsonic_credential<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SubsonicCredentialInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn regenerate_subsonic_credential<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<SubsonicCredentialInfo, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn revoke_subsonic_credential<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait ISyncService {
}

pub trait ITimecodeTagService {
    fn create_tag<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, tag_type: TimecodeTagType, text: String, timestamp_ms: i64, end_ms: Option<i64>, action: TimecodeTagAction, fade: bool) -> Pin<Box<dyn std::future::Future<Output = Result<TimecodeTag, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_tags<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<TimecodeTag>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn update_tag<'life0, 'async_trait>(&'life0 self, tag_id: PlatformUUID, tag_type: TimecodeTagType, text: String, timestamp_ms: i64, end_ms: Option<i64>, action: Option<TimecodeTagAction>, fade: Option<bool>) -> Pin<Box<dyn std::future::Future<Output = Result<TimecodeTag, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete_tag<'life0, 'async_trait>(&'life0 self, tag_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn replace_tags<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, tags: Vec<TimecodeTagInput>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<TimecodeTag>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_tags<'life0, 'async_trait>(&'life0 self, tag_type: Option<TimecodeTagType>, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<TimecodeTag>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IUiService {
    fn list_contributions<'life0, 'async_trait>(&'life0 self, kind: Option<UiContributionKind>, slot: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiContributionInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn render_slot<'life0, 'async_trait>(&'life0 self, slot: String, context: UiContext) -> Pin<Box<dyn std::future::Future<Output = Result<UiSlotRender, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn render<'life0, 'async_trait>(&'life0 self, contribution_id: String, context: UiContext) -> Pin<Box<dyn std::future::Future<Output = Result<UiRender, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn subscribe(&self, contribution_id: String, entity_id: Option<PlatformUUID>) -> RpcStream<UiRender>;
    fn subscribe_live(&self, contribution_id: String, key: String, entity_id: Option<PlatformUUID>) -> RpcStream<UiLiveUpdate>;
    fn subscribe_with_context(&self, contribution_id: String, context: UiContext) -> RpcStream<UiRender>;
    fn subscribe_live_with_context(&self, contribution_id: String, key: String, context: UiContext) -> RpcStream<UiLiveUpdate>;
    fn invoke<'life0, 'async_trait>(&'life0 self, contribution_id: String, action_id: String, payload: UiInvokePayload) -> Pin<Box<dyn std::future::Future<Output = Result<UiInvokeResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search<'life0, 'async_trait>(&'life0 self, contribution_id: String, key: String, query: String, context: UiContext) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiOption>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn dispatch_hook<'life0, 'async_trait>(&'life0 self, event: UiHookEvent) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiHookHandler>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_hook_handlers<'life0, 'async_trait>(&'life0 self, kind: Option<UiHookKind>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiHookHandlerInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn intake<'life0, 'async_trait>(&'life0 self, items: Vec<IntakeItem>, resolver_id: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<UiIntakeResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn resolve_intake<'life0, 'async_trait>(&'life0 self, items: Vec<IntakeItem>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiHookHandler>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_home_cards<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<UiHomeLayout, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_home_card_pinned<'life0, 'async_trait>(&'life0 self, contribution_id: String, pinned: bool) -> Pin<Box<dyn std::future::Future<Output = Result<UiHomeLayout, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_home_card_order<'life0, 'async_trait>(&'life0 self, contribution_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<UiHomeLayout, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IUserPlaylistBackupService {
    fn create_backup<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn list_backups<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<BackupInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn restore_backup<'life0, 'async_trait>(&'life0 self, file_name: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_backup_content<'life0, 'async_trait>(&'life0 self, file_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserPlaylistBackup>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete_backup<'life0, 'async_trait>(&'life0 self, file_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IUserPlaylistService {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn ranked_search<'life0, 'async_trait>(&'life0 self, creator: Option<PlatformUUID>, page: i32, page_size: i32, query: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_playlists<'life0, 'async_trait>(&'life0 self, creator: Option<PlatformUUID>, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_color<'life0, 'async_trait>(&'life0 self, creator: Option<PlatformUUID>, page: i32, page_size: i32, color: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn delete<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_or_add_playlist<'life0, 'async_trait>(&'life0 self, user_id: PlatformUUID, custom_identifier: Option<String>, playlist: InsertablePlaylist) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn add_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, song_ids: Vec<(i64, PlatformUUID)>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn add_songs_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, song_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn add_album_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, album_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn add_playlist_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, source_playlist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn add_user_playlist_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, source_playlist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn remove_from_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, song_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_playlist_image<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, image_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_playlist_from_artists<'life0, 'async_trait>(&'life0 self, user_id: PlatformUUID, name: String, artist_ids: Vec<PlatformUUID>, max_songs_per_artist: i32, sort_strategy: ArtistPlaylistSortStrategy) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_public<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, is_public: bool) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_share<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, user_id: PlatformUUID, access: PlaylistAccess) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn remove_share<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, user_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn shared_playlists<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn transfer_ownership<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, new_owner_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IUserService {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn by_username<'life0, 'async_trait>(&'life0 self, username: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn me<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<User, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_users<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_profiles<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserProfile>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_profile_image<'life0, 'async_trait>(&'life0 self, bytes: serde_bytes::ByteBuf) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_display_name<'life0, 'async_trait>(&'life0 self, name: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_capabilities<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, capabilities: Vec<UserCapability>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn create_user<'life0, 'async_trait>(&'life0 self, user: AuthenticationRequest, is_admin: bool, capabilities: Vec<UserCapability>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IImportService {
    fn logs(&self, ) -> RpcStream<LogLine>;
    fn current_import<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<ImportQueueEntry>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn import_queue<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ImportQueueEntry>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn finished_imports<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<FinishedImportQueueEntry>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn sync_favourites_available<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn sync_favourites<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn import_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PrefixedId>, r#type: Type, importer: Option<ImportBackend>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn import_urls<'life0, 'async_trait>(&'life0 self, urls: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_importer_for_url<'life0, 'async_trait>(&'life0 self, url: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<ImportBackend>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn exists_by_original_id<'life0, 'async_trait>(&'life0 self, id: PrefixedId, r#type: Type) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_import_service<'life0, 'async_trait>(&'life0 self, service: ImportBackend) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_import_service<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ImportBackend, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_import_services<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ImportBackend>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_importer_capabilities<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Vec<ImporterCapability>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn set_import_credentials<'life0, 'async_trait>(&'life0 self, backend: ImportBackend, credentials: ImporterCredentials) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn import_authorized<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn import_login(&self, ) -> RpcStream<String>;
    fn tidal_sync_authorized<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_auth_url<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<String, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn kill_all_child_processes<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search<'life0, 'async_trait>(&'life0 self, query: Option<String>, title: Option<String>, artist: Option<String>, count: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ImportSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_albums<'life0, 'async_trait>(&'life0 self, query: Option<String>, title: Option<String>, artist: Option<String>, count: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ImportAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait ILinkResolverService {
    fn resolve_platform_links<'life0, 'async_trait>(&'life0 self, urls: Vec<String>, isrc: Option<String>, upc: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IMetadataService {
    fn get_supported_features<'life0, 'async_trait>(&'life0 self, r#type: MetadataType) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Feature>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn all_metadata_types<'life0, 'async_trait>(&'life0 self, features: Vec<Feature>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<MetadataType>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_artists<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, query: String, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, query: String, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_albums<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, query: String, limit: i32, include_tracks: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_album_id_by_track_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, track_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_image_url_by_album_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, album_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_artist_by_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<IMetadataServiceArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_album_by_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<IMetadataServiceAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_track_by_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_image_url_by_artist_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_image_url_by_album_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_image_url_by_track_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_image_urls_by_album_ids<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, album_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Vec<IMetadataServiceImage>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_image_url_by_image_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, image_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_track_by_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, track_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_track_by_isrc<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, isrc: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_tracks_by_ids<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, track_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_albums_by_ids<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, album_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_album_by_barcode<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, barcode: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<IMetadataServiceAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn album_exists_by_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, album_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_artists_by_ids<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, artist_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub trait IMusicBrainzService {
    fn get_artist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_recording<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRecording>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_recording_by_isrc<'life0, 'async_trait>(&'life0 self, isrc: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRecording>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_release<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_release_group<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzReleaseGroup>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_recording<'life0, 'async_trait>(&'life0 self, title: String, artists: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRecording>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_release<'life0, 'async_trait>(&'life0 self, title: String, artists: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn search_release_by_barcode<'life0, 'async_trait>(&'life0 self, barcode: String, artists: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
    fn get_releases_by_release_group<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<MusicBrainzRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait;
}

pub struct RpcClient { pub manager: *mut NativeRpcManager }
unsafe impl Send for RpcClient {}
unsafe impl Sync for RpcClient {}
impl RpcClient {
    pub async fn call<T: Serialize, R: for<'de> Deserialize<'de>>(&self, service: &str, method: &str, args: &T) -> Result<R, String> {
        let s_c = CString::new(service).unwrap(); let m_c = CString::new(method).unwrap();
        let arg_bytes = serde_cbor::to_vec(args).map_err(|e| e.to_string())?;
        let mut out_len: c_int = 0;
        let res_ptr = unsafe { common_rpc_call(self.manager, s_c.as_ptr(), m_c.as_ptr(), arg_bytes.as_ptr(), arg_bytes.len() as c_int, &mut out_len) };
        if res_ptr.is_null() { return Err("RPC Error".into()); }
        let res = unsafe { std::slice::from_raw_parts(res_ptr, out_len as usize) };
        let envelope: RpcEnvelope = serde_cbor::from_slice(res).map_err(|e| e.to_string())?;
        unsafe { common_rpc_free_buffer(res_ptr) };
        if let Some(err) = envelope.error { return Err(err); }
        let data = envelope.data.ok_or("No data in envelope")?;
        let val = serde_cbor::from_slice(&data).map_err(|e| e.to_string())?;
        Ok(val)
    }

    pub fn subscribe<T: Serialize, R: for<'de> Deserialize<'de> + Send + 'static>(&self, service: &str, method: &str, args: &T) -> RpcStream<R> {
        let (tx, rx) = mpsc::unbounded_channel();
        let tx_box = Box::new(tx);
        let s_c = CString::new(service).unwrap(); let m_c = CString::new(method).unwrap();
        let arg_bytes = serde_cbor::to_vec(args).unwrap();
        let job = unsafe { common_rpc_subscribe(self.manager, s_c.as_ptr(), m_c.as_ptr(), arg_bytes.as_ptr(), arg_bytes.len() as c_int, Box::into_raw(tx_box) as *mut c_void, flow_callback_handler::<R>) };
        RpcStream::new(rx, job)
    }

    pub fn set_url(&self, url: &str) {
        let url_c = CString::new(url).unwrap();
        unsafe { common_rpc_set_url(self.manager, url_c.as_ptr()) };
    }

    pub fn get_url(&self) -> Option<String> {
        let ptr = unsafe { common_rpc_get_url(self.manager) };
        if ptr.is_null() { return None; }
        let s = unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() };
        unsafe { common_rpc_free_buffer(ptr as *mut u8) };
        Some(s)
    }

    pub fn validate_server(&self, host: &str, port: i32, path: Option<&str>, use_ssl: bool) -> ServerValidationResult {
        let host_c = CString::new(host).unwrap();
        let path_c = CString::new(path.unwrap_or("/")).unwrap();
        let res = unsafe { common_rpc_validate_server(self.manager, host_c.as_ptr(), port as c_int, path_c.as_ptr(), use_ssl) };
        ServerValidationResult {
            validated: res != 0,
            use_ssl: res == 2,
        }
    }

    pub fn update_auth(&self, response: &AuthenticationResponse) {
        let arg_bytes = serde_cbor::to_vec(response).unwrap();
        unsafe { common_rpc_update_auth(self.manager, arg_bytes.as_ptr(), arg_bytes.len() as c_int) };
    }

    pub fn is_authenticated(&self) -> bool {
        unsafe { common_rpc_is_authenticated(self.manager) }
    }

    pub fn get_auth_token(&self) -> Option<String> {
        let ptr = unsafe { common_rpc_get_auth_token(self.manager) };
        if ptr.is_null() { return None; }
        let s = unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() };
        unsafe { common_rpc_free_buffer(ptr as *mut u8) };
        Some(s)
    }

    pub fn get_refresh_token(&self) -> Option<String> {
        let ptr = unsafe { common_rpc_get_refresh_token(self.manager) };
        if ptr.is_null() { return None; }
        let s = unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() };
        unsafe { common_rpc_free_buffer(ptr as *mut u8) };
        Some(s)
    }

    pub fn is_token_expired(&self) -> bool {
        unsafe { common_rpc_is_token_expired(self.manager) }
    }
}
impl IIndexer for RpcClient {
    fn start(&self, ) -> RpcStream<String> {
        self.subscribe("IIndexer", "start", &())
    }
    fn index_paths(&self, paths: Vec<String>) -> RpcStream<String> {
        self.subscribe("IIndexer", "indexPaths", &paths)
    }
}
impl IAlbumService for RpcClient {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "byId", &id).await
        })
    }
    fn by_music_brainz_id<'life0, 'async_trait>(&'life0 self, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "byMusicBrainzId", &mb_id).await
        })
    }
    fn by_music_brainz_ids<'life0, 'async_trait>(&'life0 self, mb_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Option<Album>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "byMusicBrainzIds", &mb_ids).await
        })
    }
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "byIds", &ids).await
        })
    }
    fn by_original_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PrefixedId>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "byOriginalIds", &ids).await
        })
    }
    fn by_original_urls<'life0, 'async_trait>(&'life0 self, urls: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Option<Album>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "byOriginalUrls", &urls).await
        })
    }
    fn versions<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "versions", &id).await
        })
    }
    fn by_version_group<'life0, 'async_trait>(&'life0 self, version_group_id: PlatformUUID, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IAlbumServiceByVersionGroupArgs { version_group_id, explicit };
            self.call("IAlbumService", "byVersionGroup", &args).await
        })
    }
    fn by_name<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, name: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IAlbumServiceByNameArgs { page, page_size, name };
            self.call("IAlbumService", "byName", &args).await
        })
    }
    fn ranked_search<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IAlbumServiceRankedSearchArgs { page, page_size, query };
            self.call("IAlbumService", "rankedSearch", &args).await
        })
    }
    fn all_albums<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, explicit: Option<bool>) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IAlbumServiceAllAlbumsArgs { page, page_size, explicit };
            self.call("IAlbumService", "allAlbums", &args).await
        })
    }
    fn by_color<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, color: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IAlbumServiceByColorArgs { page, page_size, color, range };
            self.call("IAlbumService", "byColor", &args).await
        })
    }
    fn update_album<'life0, 'async_trait>(&'life0 self, album: Album) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "updateAlbum", &album).await
        })
    }
    fn delete_albums<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "deleteAlbums", &ids).await
        })
    }
    fn fetch_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "fetchMusicBrainzId", &id).await
        })
    }
    fn set_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, music_brainz_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IAlbumServiceSetMusicBrainzIdArgs { id, music_brainz_id };
            self.call("IAlbumService", "setMusicBrainzId", &args).await
        })
    }
    fn by_artist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, artist_id: PlatformUUID, singles: bool, explicit: Option<bool>) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IAlbumServiceByArtistArgs { page, page_size, artist_id, singles, explicit };
            self.call("IAlbumService", "byArtist", &args).await
        })
    }
    fn extended_metadata<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<AlbumExtendedMetadata>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAlbumService", "extendedMetadata", &id).await
        })
    }
}
impl IAnimatedImageService for RpcClient {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<AnimatedImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAnimatedImageService", "byId", &id).await
        })
    }
    fn by_hash<'life0, 'async_trait>(&'life0 self, hash: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<AnimatedImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAnimatedImageService", "byHash", &hash).await
        })
    }
    fn get_cover_hashes<'life0, 'async_trait>(&'life0 self, hashes: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAnimatedImageService", "getCoverHashes", &hashes).await
        })
    }
    fn get_animated_image_data<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<serde_bytes::ByteBuf>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAnimatedImageService", "getAnimatedImageData", &id).await
        })
    }
    fn create_animated_image<'life0, 'async_trait>(&'life0 self, bytes: serde_bytes::ByteBuf, origin: String) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IAnimatedImageServiceCreateAnimatedImageArgs { bytes, origin };
            self.call("IAnimatedImageService", "createAnimatedImage", &args).await
        })
    }
    fn create_batch<'life0, 'async_trait>(&'life0 self, images: Vec<InsertableAnimatedImage>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAnimatedImageService", "createBatch", &images).await
        })
    }
}
impl IApiKeyService for RpcClient {
    fn create_api_key<'life0, 'async_trait>(&'life0 self, label: String, scopes: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<String, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IApiKeyServiceCreateApiKeyArgs { label, scopes };
            self.call("IApiKeyService", "createApiKey", &args).await
        })
    }
    fn get_api_key_string<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IApiKeyService", "getApiKeyString", &id).await
        })
    }
    fn list_available_scopes<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ApiKeyScopeInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IApiKeyService", "listAvailableScopes", &()).await
        })
    }
    fn list_api_permissions<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ApiServicePermissions>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IApiKeyService", "listApiPermissions", &()).await
        })
    }
    fn list_api_keys<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ApiKeyInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IApiKeyService", "listApiKeys", &()).await
        })
    }
    fn revoke_api_key<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IApiKeyService", "revokeApiKey", &id).await
        })
    }
}
impl IArtistService for RpcClient {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IArtistService", "byId", &id).await
        })
    }
    fn by_music_brainz_id<'life0, 'async_trait>(&'life0 self, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IArtistService", "byMusicBrainzId", &mb_id).await
        })
    }
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IArtistService", "byIds", &ids).await
        })
    }
    fn ranked_search<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceRankedSearchArgs { page, page_size, query };
            self.call("IArtistService", "rankedSearch", &args).await
        })
    }
    fn set_group<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, artist_ids: Option<Vec<PlatformUUID>>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceSetGroupArgs { id, artist_ids };
            self.call("IArtistService", "setGroup", &args).await
        })
    }
    fn by_group<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, group_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceByGroupArgs { page, page_size, group_id };
            self.call("IArtistService", "byGroup", &args).await
        })
    }
    fn merge_artists<'life0, 'async_trait>(&'life0 self, merge_artists: MergeArtists) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IArtistService", "mergeArtists", &merge_artists).await
        })
    }
    fn split_artist<'life0, 'async_trait>(&'life0 self, split_artist: SplitArtist) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IArtistService", "splitArtist", &split_artist).await
        })
    }
    fn all_artists<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceAllArtistsArgs { page, page_size };
            self.call("IArtistService", "allArtists", &args).await
        })
    }
    fn by_color<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, color: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceByColorArgs { page, page_size, color, range };
            self.call("IArtistService", "byColor", &args).await
        })
    }
    fn create_artist<'life0, 'async_trait>(&'life0 self, name: String, is_group: bool, about: String, music_brainz_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Artist, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceCreateArtistArgs { name, is_group, about, music_brainz_id };
            self.call("IArtistService", "createArtist", &args).await
        })
    }
    fn search_artist_on_music_brainz<'life0, 'async_trait>(&'life0 self, query: String, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<MusicBrainzArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceSearchArtistOnMusicBrainzArgs { query, page, page_size };
            self.call("IArtistService", "searchArtistOnMusicBrainz", &args).await
        })
    }
    fn fetch_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IArtistService", "fetchMusicBrainzId", &id).await
        })
    }
    fn set_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, music_brainz_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceSetMusicBrainzIdArgs { id, music_brainz_id };
            self.call("IArtistService", "setMusicBrainzId", &args).await
        })
    }
    fn search_artist_images<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, query: String, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceSearchArtistImagesArgs { r#type, query, limit };
            self.call("IArtistService", "searchArtistImages", &args).await
        })
    }
    fn set_artist_image_by_url<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, url: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Artist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceSetArtistImageByUrlArgs { id, url };
            self.call("IArtistService", "setArtistImageByUrl", &args).await
        })
    }
    fn artists_without_music_brainz_id(&self, ) -> RpcStream<Artist> {
        self.subscribe("IArtistService", "artistsWithoutMusicBrainzId", &())
    }
    fn artist_ids_without_music_brainz_id(&self, ) -> RpcStream<PlatformUUID> {
        self.subscribe("IArtistService", "artistIdsWithoutMusicBrainzId", &())
    }
    fn top_songs<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID, limit: i32, order: ArtistTopSongOrder) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ArtistTopSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceTopSongsArgs { artist_id, limit, order };
            self.call("IArtistService", "topSongs", &args).await
        })
    }
    fn aliases<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ArtistAlias>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IArtistService", "aliases", &id).await
        })
    }
    fn add_alias<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID, name: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceAddAliasArgs { artist_id, name };
            self.call("IArtistService", "addAlias", &args).await
        })
    }
    fn remove_alias<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID, name: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IArtistServiceRemoveAliasArgs { artist_id, name };
            self.call("IArtistService", "removeAlias", &args).await
        })
    }
}
impl IAudioAnalysisService for RpcClient {
    fn get_audio_data<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SongAudioData>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAudioAnalysisService", "getAudioData", &song_id).await
        })
    }
    fn get_audio_timeline<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SongAudioTimeline>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAudioAnalysisService", "getAudioTimeline", &song_id).await
        })
    }
    fn analyze_song<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAudioAnalysisService", "analyzeSong", &song_id).await
        })
    }
}
impl IAuthService for RpcClient {
    fn authenticate<'life0, 'async_trait>(&'life0 self, username: String, password: String) -> Pin<Box<dyn std::future::Future<Output = Result<AuthenticationResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IAuthServiceAuthenticateArgs { username, password };
            self.call("IAuthService", "authenticate", &args).await
        })
    }
    fn refresh_token<'life0, 'async_trait>(&'life0 self, refresh_token: String) -> Pin<Box<dyn std::future::Future<Output = Result<AuthenticationResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAuthService", "refreshToken", &refresh_token).await
        })
    }
    fn create_device_session<'life0, 'async_trait>(&'life0 self, user_agent: String) -> Pin<Box<dyn std::future::Future<Output = Result<AuthenticationResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAuthService", "createDeviceSession", &user_agent).await
        })
    }
    fn get_login_options<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<LoginOptions, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAuthService", "getLoginOptions", &()).await
        })
    }
    fn start_oidc_login<'life0, 'async_trait>(&'life0 self, request: OidcLoginRequest) -> Pin<Box<dyn std::future::Future<Output = Result<OidcLoginStart, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAuthService", "startOidcLogin", &request).await
        })
    }
    fn finish_oidc_login<'life0, 'async_trait>(&'life0 self, completion: OidcLoginCompletion) -> Pin<Box<dyn std::future::Future<Output = Result<AuthenticationResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IAuthService", "finishOidcLogin", &completion).await
        })
    }
}
impl IBackupService for RpcClient {
    fn list_backups<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<BackupInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IBackupService", "listBackups", &()).await
        })
    }
    fn load_backup<'life0, 'async_trait>(&'life0 self, file_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IBackupService", "loadBackup", &file_name).await
        })
    }
    fn delete_backup<'life0, 'async_trait>(&'life0 self, file_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IBackupService", "deleteBackup", &file_name).await
        })
    }
    fn create_backup<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<BackupResult>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IBackupService", "createBackup", &()).await
        })
    }
}
impl IChangeService for RpcClient {
    fn observe_changes(&self, ) -> RpcStream<Change> {
        self.subscribe("IChangeService", "observeChanges", &())
    }
}
impl IChartService for RpcClient {
    fn apple_chart<'life0, 'async_trait>(&'life0 self, country: String, kind: AppleChartKind, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<AppleChart, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IChartServiceAppleChartArgs { country, kind, limit };
            self.call("IChartService", "appleChart", &args).await
        })
    }
}
impl IClientRequestService for RpcClient {
    fn observe_requests(&self, ) -> RpcStream<ClientRequest> {
        self.subscribe("IClientRequestService", "observeRequests", &())
    }
    fn connect(&self, description: ClientDescription) -> RpcStream<ClientRequest> {
        self.subscribe("IClientRequestService", "connect", &description)
    }
    fn complete<'life0, 'async_trait>(&'life0 self, request_id: PlatformUUID, status: ClientRequestStatus) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IClientRequestServiceCompleteArgs { request_id, status };
            self.call("IClientRequestService", "complete", &args).await
        })
    }
    fn get_online_devices<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<OnlineDevice>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IClientRequestService", "getOnlineDevices", &()).await
        })
    }
}
impl IClientSettingsService for RpcClient {
    fn get_settings<'life0, 'async_trait>(&'life0 self, scope: ClientSettingScope, device: Option<String>, include_deleted: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ClientSetting>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IClientSettingsServiceGetSettingsArgs { scope, device, include_deleted };
            self.call("IClientSettingsService", "getSettings", &args).await
        })
    }
    fn get_snapshot<'life0, 'async_trait>(&'life0 self, device_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<ClientSettingsSnapshot, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IClientSettingsService", "getSnapshot", &device_id).await
        })
    }
    fn get_changes<'life0, 'async_trait>(&'life0 self, scope: ClientSettingScope, since_version: i64, device: Option<String>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<ClientSettingsChanges, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IClientSettingsServiceGetChangesArgs { scope, since_version, device, limit };
            self.call("IClientSettingsService", "getChanges", &args).await
        })
    }
    fn set_settings<'life0, 'async_trait>(&'life0 self, entries: Vec<ClientSettingWrite>, scope: ClientSettingScope, device: Option<String>, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<ClientSettingsWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IClientSettingsServiceSetSettingsArgs { entries, scope, device, force };
            self.call("IClientSettingsService", "setSettings", &args).await
        })
    }
    fn get_history<'life0, 'async_trait>(&'life0 self, scope: ClientSettingScope, key: String, device: Option<String>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ClientSetting>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IClientSettingsServiceGetHistoryArgs { scope, key, device, limit };
            self.call("IClientSettingsService", "getHistory", &args).await
        })
    }
    fn restore<'life0, 'async_trait>(&'life0 self, scope: ClientSettingScope, key: String, version: i64, device: Option<String>, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<ClientSettingsWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IClientSettingsServiceRestoreArgs { scope, key, version, device, force };
            self.call("IClientSettingsService", "restore", &args).await
        })
    }
    fn observe_settings(&self, ) -> RpcStream<ClientSettingsChange> {
        self.subscribe("IClientSettingsService", "observeSettings", &())
    }
    fn get_devices<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ClientDevice>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IClientSettingsService", "getDevices", &()).await
        })
    }
    fn register_device<'life0, 'async_trait>(&'life0 self, device_id: String, name: String, platform: String) -> Pin<Box<dyn std::future::Future<Output = Result<ClientDevice, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IClientSettingsServiceRegisterDeviceArgs { device_id, name, platform };
            self.call("IClientSettingsService", "registerDevice", &args).await
        })
    }
    fn delete_device<'life0, 'async_trait>(&'life0 self, device_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IClientSettingsService", "deleteDevice", &device_id).await
        })
    }
}
impl ICollectionService for RpcClient {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MediaCollection>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ICollectionService", "byId", &id).await
        })
    }
    fn all_collections<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<MediaCollection>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ICollectionService", "allCollections", &()).await
        })
    }
    fn create_collection<'life0, 'async_trait>(&'life0 self, collection: InsertableCollection) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ICollectionService", "createCollection", &collection).await
        })
    }
    fn update_collection<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, collection: InsertableCollection) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ICollectionServiceUpdateCollectionArgs { id, collection };
            self.call("ICollectionService", "updateCollection", &args).await
        })
    }
    fn add_item<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, item_type: CollectionItemType, item_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ICollectionServiceAddItemArgs { id, item_type, item_id };
            self.call("ICollectionService", "addItem", &args).await
        })
    }
    fn remove_item<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, item_type: CollectionItemType, item_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ICollectionServiceRemoveItemArgs { id, item_type, item_id };
            self.call("ICollectionService", "removeItem", &args).await
        })
    }
    fn set_collection_image<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, image_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ICollectionServiceSetCollectionImageArgs { id, image_id };
            self.call("ICollectionService", "setCollectionImage", &args).await
        })
    }
    fn delete<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ICollectionService", "delete", &id).await
        })
    }
    fn ranked_search<'life0, 'async_trait>(&'life0 self, collection_id: PlatformUUID, query: String, explicit: bool, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<CollectionSearchResults, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ICollectionServiceRankedSearchArgs { collection_id, query, explicit, page, page_size };
            self.call("ICollectionService", "rankedSearch", &args).await
        })
    }
    fn song_ids(&self, collection_id: PlatformUUID) -> RpcStream<PlatformUUID> {
        self.subscribe("ICollectionService", "songIds", &collection_id)
    }
    fn album_ids(&self, collection_id: PlatformUUID) -> RpcStream<PlatformUUID> {
        self.subscribe("ICollectionService", "albumIds", &collection_id)
    }
    fn artist_ids(&self, collection_id: PlatformUUID) -> RpcStream<PlatformUUID> {
        self.subscribe("ICollectionService", "artistIds", &collection_id)
    }
    fn playlist_ids(&self, collection_id: PlatformUUID) -> RpcStream<PlatformUUID> {
        self.subscribe("ICollectionService", "playlistIds", &collection_id)
    }
}
impl ICoverGenerationService for RpcClient {
    fn options<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<CoverGenerationOptions, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ICoverGenerationService", "options", &()).await
        })
    }
    fn cover_info<'life0, 'async_trait>(&'life0 self, target: CoverTarget) -> Pin<Box<dyn std::future::Future<Output = Result<CoverInfo, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ICoverGenerationService", "coverInfo", &target).await
        })
    }
    fn preview_cover_image<'life0, 'async_trait>(&'life0 self, target: CoverTarget, params: CoverGenerationParams) -> Pin<Box<dyn std::future::Future<Output = Result<serde_bytes::ByteBuf, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ICoverGenerationServicePreviewCoverImageArgs { target, params };
            self.call("ICoverGenerationService", "previewCoverImage", &args).await
        })
    }
    fn apply_cover<'life0, 'async_trait>(&'life0 self, target: CoverTarget, params: CoverGenerationParams) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ICoverGenerationServiceApplyCoverArgs { target, params };
            self.call("ICoverGenerationService", "applyCover", &args).await
        })
    }
    fn reset_cover<'life0, 'async_trait>(&'life0 self, target: CoverTarget) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ICoverGenerationService", "resetCover", &target).await
        })
    }
    fn generate_missing<'life0, 'async_trait>(&'life0 self, params: CoverGenerationParams) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ICoverGenerationService", "generateMissing", &params).await
        })
    }
}
impl ICustomAudioService for RpcClient {
    fn upload_custom_audio<'life0, 'async_trait>(&'life0 self, file_data: serde_bytes::ByteBuf, file_name: String, metadata: Option<CustomMetadata>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ICustomAudioServiceUploadCustomAudioArgs { file_data, file_name, metadata };
            self.call("ICustomAudioService", "uploadCustomAudio", &args).await
        })
    }
}
impl IDbManagementService for RpcClient {
    fn export_data<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<serde_bytes::ByteBuf, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IDbManagementService", "exportData", &()).await
        })
    }
    fn import_data<'life0, 'async_trait>(&'life0 self, data: serde_bytes::ByteBuf) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IDbManagementService", "importData", &serde_bytes::Bytes::new(&data)).await
        })
    }
}
impl IDiscoveryService for RpcClient {
    fn create_song_mosaic<'life0, 'async_trait>(&'life0 self, image: serde_bytes::ByteBuf, width: i32, height: i32, page: i32, page_size: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceCreateSongMosaicArgs { image, width, height, page, page_size, range };
            self.call("IDiscoveryService", "createSongMosaic", &args).await
        })
    }
    fn create_album_mosaic<'life0, 'async_trait>(&'life0 self, image: serde_bytes::ByteBuf, width: i32, height: i32, page: i32, page_size: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Album>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceCreateAlbumMosaicArgs { image, width, height, page, page_size, range };
            self.call("IDiscoveryService", "createAlbumMosaic", &args).await
        })
    }
    fn get_similar_songs<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceGetSimilarSongsArgs { seed_song_ids, limit };
            self.call("IDiscoveryService", "getSimilarSongs", &args).await
        })
    }
    fn get_similar_songs_by_playlist<'life0, 'async_trait>(&'life0 self, playlist_id: PlatformUUID, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceGetSimilarSongsByPlaylistArgs { playlist_id, limit };
            self.call("IDiscoveryService", "getSimilarSongsByPlaylist", &args).await
        })
    }
    fn get_similar_songs_by_bpm<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceGetSimilarSongsByBpmArgs { seed_song_ids, limit };
            self.call("IDiscoveryService", "getSimilarSongsByBpm", &args).await
        })
    }
    fn get_similar_songs_by_energy<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceGetSimilarSongsByEnergyArgs { seed_song_ids, limit };
            self.call("IDiscoveryService", "getSimilarSongsByEnergy", &args).await
        })
    }
    fn get_similar_songs_by_mood<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceGetSimilarSongsByMoodArgs { seed_song_ids, limit };
            self.call("IDiscoveryService", "getSimilarSongsByMood", &args).await
        })
    }
    fn get_songs_by_same_composers<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceGetSongsBySameComposersArgs { seed_song_ids, limit };
            self.call("IDiscoveryService", "getSongsBySameComposers", &args).await
        })
    }
    fn get_songs_by_same_lyricists<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceGetSongsBySameLyricistsArgs { seed_song_ids, limit };
            self.call("IDiscoveryService", "getSongsBySameLyricists", &args).await
        })
    }
    fn get_songs_by_same_producers<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IDiscoveryServiceGetSongsBySameProducersArgs { seed_song_ids, limit };
            self.call("IDiscoveryService", "getSongsBySameProducers", &args).await
        })
    }
}
impl IEntityChangeService for RpcClient {
    fn get_window<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<EntityChangeWindow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IEntityChangeService", "getWindow", &()).await
        })
    }
    fn all_changes(&self, since: i64) -> RpcStream<EntityChange> {
        self.subscribe("IEntityChangeService", "allChanges", &since)
    }
    fn by_artist(&self, artist_id: PlatformUUID, since: i64) -> RpcStream<EntityChange> {
        let args = IEntityChangeServiceByArtistArgs { artist_id, since };
        self.subscribe("IEntityChangeService", "byArtist", &args)
    }
    fn by_album(&self, album_id: PlatformUUID, since: i64) -> RpcStream<EntityChange> {
        let args = IEntityChangeServiceByAlbumArgs { album_id, since };
        self.subscribe("IEntityChangeService", "byAlbum", &args)
    }
    fn by_playlist(&self, playlist_id: PlatformUUID, since: i64) -> RpcStream<EntityChange> {
        let args = IEntityChangeServiceByPlaylistArgs { playlist_id, since };
        self.subscribe("IEntityChangeService", "byPlaylist", &args)
    }
    fn by_collection(&self, collection_id: PlatformUUID, since: i64) -> RpcStream<EntityChange> {
        let args = IEntityChangeServiceByCollectionArgs { collection_id, since };
        self.subscribe("IEntityChangeService", "byCollection", &args)
    }
    fn deleted_since(&self, entity_type: EntityType, since: i64) -> RpcStream<EntityChange> {
        let args = IEntityChangeServiceDeletedSinceArgs { entity_type, since };
        self.subscribe("IEntityChangeService", "deletedSince", &args)
    }
}
impl IFavSyncService for RpcClient {
    fn get_latest_fav_sync<'life0, 'async_trait>(&'life0 self, service: SyncServiceType) -> Pin<Box<dyn std::future::Future<Output = Result<Option<FavSync>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IFavSyncService", "getLatestFavSync", &service).await
        })
    }
    fn insert_fav_sync<'life0, 'async_trait>(&'life0 self, service: SyncServiceType, synced_at: PlatformDate) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IFavSyncServiceInsertFavSyncArgs { service, synced_at };
            self.call("IFavSyncService", "insertFavSync", &args).await
        })
    }
}
impl IFriendQuizService for RpcClient {
    fn quiz_availability<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<QuizAvailability, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IFriendQuizService", "quizAvailability", &()).await
        })
    }
    fn estimate_quiz<'life0, 'async_trait>(&'life0 self, question_types: Vec<QuizQuestionType>, clip_seconds: i32) -> Pin<Box<dyn std::future::Future<Output = Result<QuizEstimate, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IFriendQuizServiceEstimateQuizArgs { question_types, clip_seconds };
            self.call("IFriendQuizService", "estimateQuiz", &args).await
        })
    }
    fn create_quiz(&self, request: CreateQuizRequest) -> RpcStream<QuizBuildProgress> {
        self.subscribe("IFriendQuizService", "createQuiz", &request)
    }
    fn list_quizzes<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<QuizSummary>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IFriendQuizService", "listQuizzes", &()).await
        })
    }
    fn get_quiz_link<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<QuizLink>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IFriendQuizService", "getQuizLink", &quiz_id).await
        })
    }
    fn get_quiz<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<QuizDetails>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IFriendQuizService", "getQuiz", &quiz_id).await
        })
    }
    fn mark_results_seen<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IFriendQuizService", "markResultsSeen", &quiz_id).await
        })
    }
    fn end_quiz<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IFriendQuizService", "endQuiz", &quiz_id).await
        })
    }
    fn delete_quiz<'life0, 'async_trait>(&'life0 self, quiz_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IFriendQuizService", "deleteQuiz", &quiz_id).await
        })
    }
}
impl IHandshakeService for RpcClient {
    fn handshake<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<HandshakeResponse, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHandshakeService", "handshake", &()).await
        })
    }
}
impl IHueService for RpcClient {
    fn discover_bridges<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueBridgeCandidate>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHueService", "discoverBridges", &()).await
        })
    }
    fn list_bridges<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueBridgeInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHueService", "listBridges", &()).await
        })
    }
    fn start_pairing(&self, ip: String) -> RpcStream<HuePairingStatus> {
        self.subscribe("IHueService", "startPairing", &ip)
    }
    fn remove_bridge<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHueService", "removeBridge", &bridge_id).await
        })
    }
    fn list_targets<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueTarget>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHueService", "listTargets", &bridge_id).await
        })
    }
    fn list_scenes<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueScene>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHueService", "listScenes", &bridge_id).await
        })
    }
    fn get_links<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<HueUserLink>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHueService", "getLinks", &()).await
        })
    }
    fn set_link<'life0, 'async_trait>(&'life0 self, link: HueUserLink) -> Pin<Box<dyn std::future::Future<Output = Result<HueUserLink, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHueService", "setLink", &link).await
        })
    }
    fn remove_link<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHueService", "removeLink", &bridge_id).await
        })
    }
    fn test<'life0, 'async_trait>(&'life0 self, bridge_id: PlatformUUID, targets: Vec<HueTarget>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IHueServiceTestArgs { bridge_id, targets };
            self.call("IHueService", "test", &args).await
        })
    }
    fn status<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<HueStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IHueService", "status", &()).await
        })
    }
}
impl IImageService for RpcClient {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Image>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImageService", "byId", &id).await
        })
    }
    fn by_hash<'life0, 'async_trait>(&'life0 self, hash: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Image>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImageService", "byHash", &hash).await
        })
    }
    fn get_cover_hashes<'life0, 'async_trait>(&'life0 self, hashes: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImageService", "getCoverHashes", &hashes).await
        })
    }
    fn get_image_data<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Option<serde_bytes::ByteBuf>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IImageServiceGetImageDataArgs { id, size };
            self.call("IImageService", "getImageData", &args).await
        })
    }
    fn create_image<'life0, 'async_trait>(&'life0 self, bytes: serde_bytes::ByteBuf, origin: String) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IImageServiceCreateImageArgs { bytes, origin };
            self.call("IImageService", "createImage", &args).await
        })
    }
    fn create_batch<'life0, 'async_trait>(&'life0 self, images: Vec<InsertableImage>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, PlatformUUID>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImageService", "createBatch", &images).await
        })
    }
    fn move_images<'life0, 'async_trait>(&'life0 self, old_path: String, new_path: String) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IImageServiceMoveImagesArgs { old_path, new_path };
            self.call("IImageService", "moveImages", &args).await
        })
    }
    fn generate_mosaic_image(&self, image: serde_bytes::ByteBuf, width: i32, height: i32, result_size: i32) -> RpcStream<MosaicGenerationResponse> {
        let args = IImageServiceGenerateMosaicImageArgs { image, width, height, result_size };
        self.subscribe("IImageService", "generateMosaicImage", &args)
    }
}
impl IListenBackupService for RpcClient {
    fn get_state<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupState, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBackupService", "getState", &()).await
        })
    }
    fn observe_state(&self, ) -> RpcStream<ListenBackupState> {
        self.subscribe("IListenBackupService", "observeState", &())
    }
    fn update_config<'life0, 'async_trait>(&'life0 self, config: ListenBackupConfig) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupState, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBackupService", "updateConfig", &config).await
        })
    }
    fn test_connection<'life0, 'async_trait>(&'life0 self, config: Option<ListenBackupConfig>) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupConnectionTest, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBackupService", "testConnection", &config).await
        })
    }
    fn sync_now<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupState, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBackupService", "syncNow", &()).await
        })
    }
    fn reset_cursor<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupState, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBackupService", "resetCursor", &()).await
        })
    }
    fn list_remote_servers<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ListenBackupRemoteServer>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBackupService", "listRemoteServers", &()).await
        })
    }
    fn restore<'life0, 'async_trait>(&'life0 self, source_server_id: Option<PlatformUUID>, unknown_user_target: Option<PlatformUUID>, adopt_server_id: bool) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBackupRestoreResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IListenBackupServiceRestoreArgs { source_server_id, unknown_user_target, adopt_server_id };
            self.call("IListenBackupService", "restore", &args).await
        })
    }
}
impl IListenBrainzService for RpcClient {
    fn link<'life0, 'async_trait>(&'life0 self, username: String, token: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBrainzStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IListenBrainzServiceLinkArgs { username, token };
            self.call("IListenBrainzService", "link", &args).await
        })
    }
    fn unlink<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBrainzService", "unlink", &()).await
        })
    }
    fn get_status<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<ListenBrainzStatus>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBrainzService", "getStatus", &()).await
        })
    }
    fn sync_now<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ListenBrainzStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBrainzService", "syncNow", &()).await
        })
    }
    fn recent_listens<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ListenedSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListenBrainzService", "recentListens", &limit).await
        })
    }
}
impl IListeningStatsService for RpcClient {
    fn get_stats<'life0, 'async_trait>(&'life0 self, range: StatsRange, timezone: String, top_limit: i32, top_order: TopOrder) -> Pin<Box<dyn std::future::Future<Output = Result<ListeningStats, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IListeningStatsServiceGetStatsArgs { range, timezone, top_limit, top_order };
            self.call("IListeningStatsService", "getStats", &args).await
        })
    }
    fn get_stats_for_period<'life0, 'async_trait>(&'life0 self, period: StatsPeriod, timezone: String, top_limit: i32, top_order: TopOrder) -> Pin<Box<dyn std::future::Future<Output = Result<ListeningStats, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IListeningStatsServiceGetStatsForPeriodArgs { period, timezone, top_limit, top_order };
            self.call("IListeningStatsService", "getStatsForPeriod", &args).await
        })
    }
    fn get_top_songs<'life0, 'async_trait>(&'life0 self, range: StatsRange, timezone: String, limit: i32, order: TopOrder) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IListeningStatsServiceGetTopSongsArgs { range, timezone, limit, order };
            self.call("IListeningStatsService", "getTopSongs", &args).await
        })
    }
    fn link_unmatched_track<'life0, 'async_trait>(&'life0 self, request: LinkUnmatchedTrackRequest) -> Pin<Box<dyn std::future::Future<Output = Result<LinkUnmatchedTrackResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListeningStatsService", "linkUnmatchedTrack", &request).await
        })
    }
    fn get_unmatched_listen_groups<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UnmatchedListenGroup>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IListeningStatsServiceGetUnmatchedListenGroupsArgs { page, page_size };
            self.call("IListeningStatsService", "getUnmatchedListenGroups", &args).await
        })
    }
    fn get_linked_listen_groups<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<LinkedListenGroup>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IListeningStatsService", "getLinkedListenGroups", &song_id).await
        })
    }
    fn relink_song<'life0, 'async_trait>(&'life0 self, from_song_id: PlatformUUID, to_song_id: PlatformUUID, groups: Option<Vec<LinkedListenGroupKey>>) -> Pin<Box<dyn std::future::Future<Output = Result<LinkUnmatchedTrackResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IListeningStatsServiceRelinkSongArgs { from_song_id, to_song_id, groups };
            self.call("IListeningStatsService", "relinkSong", &args).await
        })
    }
}
impl ILyricsCandidateService for RpcClient {
    fn get_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, candidate_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<LyricsCandidate>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILyricsCandidateServiceGetLyricsArgs { song_id, candidate_id };
            self.call("ILyricsCandidateService", "getLyrics", &args).await
        })
    }
    fn get_lyrics_info<'life0, 'async_trait>(&'life0 self, song_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<PlatformUUID, SongLyricsInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ILyricsCandidateService", "getLyricsInfo", &song_ids).await
        })
    }
    fn find_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, providers: Option<Vec<String>>, refresh: bool) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILyricsCandidateServiceFindLyricsArgs { song_id, providers, refresh };
            self.call("ILyricsCandidateService", "findLyrics", &args).await
        })
    }
    fn find_lyrics_by_query<'life0, 'async_trait>(&'life0 self, title: String, artist: String, album: Option<String>, duration_ms: Option<i64>, providers: Option<Vec<String>>) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILyricsCandidateServiceFindLyricsByQueryArgs { title, artist, album, duration_ms, providers };
            self.call("ILyricsCandidateService", "findLyricsByQuery", &args).await
        })
    }
    fn get_lyrics_candidates<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, include_content: bool) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILyricsCandidateServiceGetLyricsCandidatesArgs { song_id, include_content };
            self.call("ILyricsCandidateService", "getLyricsCandidates", &args).await
        })
    }
    fn get_lyrics_candidate<'life0, 'async_trait>(&'life0 self, candidate_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<LyricsCandidate>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ILyricsCandidateService", "getLyricsCandidate", &candidate_id).await
        })
    }
    fn set_synced_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, lyrics: Option<SyncedLyrics>) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILyricsCandidateServiceSetSyncedLyricsArgs { song_id, lyrics };
            self.call("ILyricsCandidateService", "setSyncedLyrics", &args).await
        })
    }
    fn import_synced_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, file: LyricsImport) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILyricsCandidateServiceImportSyncedLyricsArgs { song_id, file };
            self.call("ILyricsCandidateService", "importSyncedLyrics", &args).await
        })
    }
    fn set_preferred_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, candidate_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<LyricsSearchResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILyricsCandidateServiceSetPreferredLyricsArgs { song_id, candidate_id };
            self.call("ILyricsCandidateService", "setPreferredLyrics", &args).await
        })
    }
    fn get_lyrics_providers<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<LyricsProviderInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ILyricsCandidateService", "getLyricsProviders", &()).await
        })
    }
    fn stream_lyrics(&self, song_id: PlatformUUID, providers: Option<Vec<String>>) -> RpcStream<LyricsCandidate> {
        let args = ILyricsCandidateServiceStreamLyricsArgs { song_id, providers };
        self.subscribe("ILyricsCandidateService", "streamLyrics", &args)
    }
}
impl ILyricsSearch for RpcClient {
    fn search_lyrics<'life0, 'async_trait>(&'life0 self, artist: String, title: String, synced_only: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILyricsSearchSearchLyricsArgs { artist, title, synced_only };
            self.call("ILyricsSearch", "searchLyrics", &args).await
        })
    }
}
impl ILyricsService for RpcClient {
    fn get_synced_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SyncedLyrics>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ILyricsService", "getSyncedLyrics", &song_id).await
        })
    }
    fn transcribe_lyrics<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, lyrics: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SyncedLyrics>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILyricsServiceTranscribeLyricsArgs { song_id, lyrics };
            self.call("ILyricsService", "transcribeLyrics", &args).await
        })
    }
    fn start_sync_worker<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ILyricsService", "startSyncWorker", &()).await
        })
    }
}
impl IMirrorService for RpcClient {
    fn get_server_paths<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<RemoteServerPaths, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IMirrorService", "getServerPaths", &()).await
        })
    }
    fn get_songs(&self, ) -> RpcStream<Song> {
        self.subscribe("IMirrorService", "getSongs", &())
    }
    fn get_artists(&self, ) -> RpcStream<Artist> {
        self.subscribe("IMirrorService", "getArtists", &())
    }
    fn get_artist_aliases(&self, ) -> RpcStream<ArtistAlias> {
        self.subscribe("IMirrorService", "getArtistAliases", &())
    }
    fn get_artist_split_aliases(&self, ) -> RpcStream<ArtistSplitAlias> {
        self.subscribe("IMirrorService", "getArtistSplitAliases", &())
    }
    fn get_albums(&self, ) -> RpcStream<Album> {
        self.subscribe("IMirrorService", "getAlbums", &())
    }
    fn get_playlists(&self, ) -> RpcStream<Playlist> {
        self.subscribe("IMirrorService", "getPlaylists", &())
    }
    fn get_user_playlists(&self, ) -> RpcStream<UserPlaylist> {
        self.subscribe("IMirrorService", "getUserPlaylists", &())
    }
    fn get_image_metadata(&self, ) -> RpcStream<Image> {
        self.subscribe("IMirrorService", "getImageMetadata", &())
    }
    fn get_song_data(&self, song_id: PlatformUUID, quality: i32, chunk_size: i32, force: bool) -> RpcStream<serde_bytes::ByteBuf> {
        let args = IMirrorServiceGetSongDataArgs { song_id, quality, chunk_size, force };
        self.subscribe("IMirrorService", "getSongData", &args)
    }
    fn get_users(&self, ) -> RpcStream<User> {
        self.subscribe("IMirrorService", "getUsers", &())
    }
    fn get_user_password_hashes(&self, ) -> RpcStream<UserPasswordHash> {
        self.subscribe("IMirrorService", "getUserPasswordHashes", &())
    }
    fn get_songs_by_playlist(&self, playlist_id: PlatformUUID) -> RpcStream<Song> {
        self.subscribe("IMirrorService", "getSongsByPlaylist", &playlist_id)
    }
    fn get_songs_by_user_playlist(&self, playlist_id: PlatformUUID) -> RpcStream<Song> {
        self.subscribe("IMirrorService", "getSongsByUserPlaylist", &playlist_id)
    }
    fn get_liked_songs(&self, user_id: PlatformUUID) -> RpcStream<Song> {
        self.subscribe("IMirrorService", "getLikedSongs", &user_id)
    }
}
impl IPlaybackService for RpcClient {
    fn get_playback_state<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PlaybackState>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPlaybackService", "getPlaybackState", &session_id).await
        })
    }
    fn set_playback_state<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID, state: PlaybackState) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPlaybackServiceSetPlaybackStateArgs { session_id, state };
            self.call("IPlaybackService", "setPlaybackState", &args).await
        })
    }
    fn observe_playback_state(&self, session_id: PlatformUUID) -> RpcStream<PlaybackState> {
        self.subscribe("IPlaybackService", "observePlaybackState", &session_id)
    }
}
impl IPlaylistService for RpcClient {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPlaylistService", "byId", &id).await
        })
    }
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPlaylistService", "byIds", &ids).await
        })
    }
    fn by_id_full<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<(String, Vec<PlaylistEntry>)>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPlaylistService", "byIdFull", &id).await
        })
    }
    fn by_name<'life0, 'async_trait>(&'life0 self, name: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPlaylistService", "byName", &name).await
        })
    }
    fn ranked_search<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPlaylistServiceRankedSearchArgs { page, page_size, query };
            self.call("IPlaylistService", "rankedSearch", &args).await
        })
    }
    fn all_playlists<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPlaylistServiceAllPlaylistsArgs { page, page_size };
            self.call("IPlaylistService", "allPlaylists", &args).await
        })
    }
    fn delete<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPlaylistService", "delete", &id).await
        })
    }
}
impl IPodcastService for RpcClient {
    fn subscribe<'life0, 'async_trait>(&'life0 self, feed_url: String) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastShow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "subscribe", &feed_url).await
        })
    }
    fn subscribe_to_show<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastShow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "subscribeToShow", &show_id).await
        })
    }
    fn unsubscribe<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "unsubscribe", &show_id).await
        })
    }
    fn get_subscriptions<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastShow>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "getSubscriptions", &()).await
        })
    }
    fn browse_shows<'life0, 'async_trait>(&'life0 self, query: String, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastShow>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPodcastServiceBrowseShowsArgs { query, page, page_size };
            self.call("IPodcastService", "browseShows", &args).await
        })
    }
    fn search_index<'life0, 'async_trait>(&'life0 self, query: String, limit: i32, indexes: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastIndexResult>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPodcastServiceSearchIndexArgs { query, limit, indexes };
            self.call("IPodcastService", "searchIndex", &args).await
        })
    }
    fn get_indexes<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastIndexInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "getIndexes", &()).await
        })
    }
    fn get_show<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PodcastShow>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "getShow", &show_id).await
        })
    }
    fn get_episodes<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID, page: i32, page_size: i32, newest_first: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPodcastServiceGetEpisodesArgs { show_id, page, page_size, newest_first };
            self.call("IPodcastService", "getEpisodes", &args).await
        })
    }
    fn get_episode<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "getEpisode", &episode_id).await
        })
    }
    fn get_episodes_by_ids<'life0, 'async_trait>(&'life0 self, episode_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "getEpisodesByIds", &episode_ids).await
        })
    }
    fn get_episode_window<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID, older: i32, newer: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPodcastServiceGetEpisodeWindowArgs { episode_id, older, newer };
            self.call("IPodcastService", "getEpisodeWindow", &args).await
        })
    }
    fn search_episodes<'life0, 'async_trait>(&'life0 self, query: String, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPodcastServiceSearchEpisodesArgs { query, page, page_size };
            self.call("IPodcastService", "searchEpisodes", &args).await
        })
    }
    fn get_latest_episodes<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPodcastServiceGetLatestEpisodesArgs { page, page_size };
            self.call("IPodcastService", "getLatestEpisodes", &args).await
        })
    }
    fn get_in_progress<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPodcastServiceGetInProgressArgs { page, page_size };
            self.call("IPodcastService", "getInProgress", &args).await
        })
    }
    fn get_last_played<'life0, 'async_trait>(&'life0 self, include_completed: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PodcastEpisode>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "getLastPlayed", &include_completed).await
        })
    }
    fn report_playback<'life0, 'async_trait>(&'life0 self, report: EpisodePlaybackReport) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastEpisodeProgress, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "reportPlayback", &report).await
        })
    }
    fn set_played<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID, played: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastEpisodeProgress, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPodcastServiceSetPlayedArgs { episode_id, played };
            self.call("IPodcastService", "setPlayed", &args).await
        })
    }
    fn observe_progress(&self, ) -> RpcStream<PodcastEpisodeProgress> {
        self.subscribe("IPodcastService", "observeProgress", &())
    }
    fn refresh_show<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastShow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "refreshShow", &show_id).await
        })
    }
    fn update_show_settings<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID, settings: PodcastShowSettings) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastShow, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IPodcastServiceUpdateShowSettingsArgs { show_id, settings };
            self.call("IPodcastService", "updateShowSettings", &args).await
        })
    }
    fn import_episode<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastEpisode, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "importEpisode", &episode_id).await
        })
    }
    fn remove_import<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastEpisode, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "removeImport", &episode_id).await
        })
    }
    fn delete_show<'life0, 'async_trait>(&'life0 self, show_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "deleteShow", &show_id).await
        })
    }
    fn scan_local<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<PodcastScanResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "scanLocal", &()).await
        })
    }
    fn stream_episode(&self, episode_id: PlatformUUID, offset: i64, chunk_size: i32) -> RpcStream<serde_bytes::ByteBuf> {
        let args = IPodcastServiceStreamEpisodeArgs { episode_id, offset, chunk_size };
        self.subscribe("IPodcastService", "streamEpisode", &args)
    }
    fn get_stream_size<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "getStreamSize", &episode_id).await
        })
    }
    fn get_transcripts<'life0, 'async_trait>(&'life0 self, episode_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<PodcastTranscript>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "getTranscripts", &episode_id).await
        })
    }
    fn get_transcript<'life0, 'async_trait>(&'life0 self, transcript_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<PodcastTranscriptContent>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IPodcastService", "getTranscript", &transcript_id).await
        })
    }
}
impl IQueueService for RpcClient {
    fn get_queue_info<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<QueueInfo, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IQueueService", "getQueueInfo", &()).await
        })
    }
    fn get_queue<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, include_songs: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<QueueItem>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceGetQueueArgs { page, page_size, include_songs };
            self.call("IQueueService", "getQueue", &args).await
        })
    }
    fn observe_queue(&self, ) -> RpcStream<QueueInfo> {
        self.subscribe("IQueueService", "observeQueue", &())
    }
    fn begin_upload<'life0, 'async_trait>(&'life0 self, base_version: i64, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueUploadStart, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceBeginUploadArgs { base_version, force };
            self.call("IQueueService", "beginUpload", &args).await
        })
    }
    fn upload_page<'life0, 'async_trait>(&'life0 self, upload_id: PlatformUUID, items: Vec<QueueItem>) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceUploadPageArgs { upload_id, items };
            self.call("IQueueService", "uploadPage", &args).await
        })
    }
    fn commit_upload<'life0, 'async_trait>(&'life0 self, upload_id: PlatformUUID, meta: QueueMeta, request_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceCommitUploadArgs { upload_id, meta, request_id };
            self.call("IQueueService", "commitUpload", &args).await
        })
    }
    fn cancel_upload<'life0, 'async_trait>(&'life0 self, upload_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IQueueService", "cancelUpload", &upload_id).await
        })
    }
    fn insert<'life0, 'async_trait>(&'life0 self, base_version: i64, position: i32, items: Vec<QueueItem>, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceInsertArgs { base_version, position, items, force };
            self.call("IQueueService", "insert", &args).await
        })
    }
    fn remove<'life0, 'async_trait>(&'life0 self, base_version: i64, queue_ids: Vec<i64>, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceRemoveArgs { base_version, queue_ids, force };
            self.call("IQueueService", "remove", &args).await
        })
    }
    fn move<'life0, 'async_trait>(&'life0 self, base_version: i64, queue_id: i64, to_position: i32, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceMoveArgs { base_version, queue_id, to_position, force };
            self.call("IQueueService", "move", &args).await
        })
    }
    fn set_current_index<'life0, 'async_trait>(&'life0 self, base_version: i64, current_index: i32, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceSetCurrentIndexArgs { base_version, current_index, force };
            self.call("IQueueService", "setCurrentIndex", &args).await
        })
    }
    fn set_modes<'life0, 'async_trait>(&'life0 self, base_version: i64, shuffle_mode: bool, repeat_mode: RepeatMode, force: bool) -> Pin<Box<dyn std::future::Future<Output = Result<QueueWriteResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceSetModesArgs { base_version, shuffle_mode, repeat_mode, force };
            self.call("IQueueService", "setModes", &args).await
        })
    }
    fn set_sync_enabled<'life0, 'async_trait>(&'life0 self, enabled: bool, device_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IQueueServiceSetSyncEnabledArgs { enabled, device_name };
            self.call("IQueueService", "setSyncEnabled", &args).await
        })
    }
    fn ack_synced<'life0, 'async_trait>(&'life0 self, version: i64) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IQueueService", "ackSynced", &version).await
        })
    }
    fn get_sync_devices<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<QueueSyncDevice>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IQueueService", "getSyncDevices", &()).await
        })
    }
    fn request_upload_from<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<ClientRequestStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IQueueService", "requestUploadFrom", &session_id).await
        })
    }
}
impl IRadioChannelService for RpcClient {
    fn list_channels<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<RadioChannel>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRadioChannelService", "listChannels", &()).await
        })
    }
    fn get_channel<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<RadioChannel>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRadioChannelService", "getChannel", &id).await
        })
    }
    fn ranked_search<'life0, 'async_trait>(&'life0 self, channel_id: PlatformUUID, query: String, explicit: bool, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<RadioChannelSearchResults, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRadioChannelServiceRankedSearchArgs { channel_id, query, explicit, page, page_size };
            self.call("IRadioChannelService", "rankedSearch", &args).await
        })
    }
    fn start_channel<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRadioChannelService", "startChannel", &id).await
        })
    }
    fn create_channel<'life0, 'async_trait>(&'life0 self, channel: InsertableRadioChannel) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRadioChannelService", "createChannel", &channel).await
        })
    }
    fn update_channel<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, channel: InsertableRadioChannel) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRadioChannelServiceUpdateChannelArgs { id, channel };
            self.call("IRadioChannelService", "updateChannel", &args).await
        })
    }
    fn delete_channel<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRadioChannelService", "deleteChannel", &id).await
        })
    }
    fn set_channel_image<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, bytes: serde_bytes::ByteBuf) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRadioChannelServiceSetChannelImageArgs { id, bytes };
            self.call("IRadioChannelService", "setChannelImage", &args).await
        })
    }
    fn add_channel_item<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, r#type: RadioChannelItemType, item_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRadioChannelServiceAddChannelItemArgs { id, r#type, item_id };
            self.call("IRadioChannelService", "addChannelItem", &args).await
        })
    }
    fn remove_channel_item<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, r#type: RadioChannelItemType, item_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRadioChannelServiceRemoveChannelItemArgs { id, r#type, item_id };
            self.call("IRadioChannelService", "removeChannelItem", &args).await
        })
    }
}
impl IRadioService for RpcClient {
    fn create_radio_session<'life0, 'async_trait>(&'life0 self, r#type: RadioType, seed: Option<RadioSeed>) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRadioServiceCreateRadioSessionArgs { r#type, seed };
            self.call("IRadioService", "createRadioSession", &args).await
        })
    }
    fn observe_radio(&self, session_id: PlatformUUID) -> RpcStream<PlatformUUID> {
        self.subscribe("IRadioService", "observeRadio", &session_id)
    }
}
impl IRecommendationService for RpcClient {
    fn get_similar_songs<'life0, 'async_trait>(&'life0 self, seed_song_ids: Vec<PlatformUUID>, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRecommendationServiceGetSimilarSongsArgs { seed_song_ids, limit };
            self.call("IRecommendationService", "getSimilarSongs", &args).await
        })
    }
    fn get_mix<'life0, 'async_trait>(&'life0 self, window: RecommendationWindow, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRecommendationServiceGetMixArgs { window, limit };
            self.call("IRecommendationService", "getMix", &args).await
        })
    }
    fn get_super_like_mix<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRecommendationService", "getSuperLikeMix", &limit).await
        })
    }
    fn get_mood_playlist<'life0, 'async_trait>(&'life0 self, mood: String, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRecommendationServiceGetMoodPlaylistArgs { mood, limit };
            self.call("IRecommendationService", "getMoodPlaylist", &args).await
        })
    }
    fn get_moods<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<MoodSummary>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRecommendationService", "getMoods", &()).await
        })
    }
}
impl IReleaseService for RpcClient {
    fn follow_artist<'life0, 'async_trait>(&'life0 self, music_brainz_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IReleaseService", "followArtist", &music_brainz_id).await
        })
    }
    fn unfollow_artist<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IReleaseService", "unfollowArtist", &artist_id).await
        })
    }
    fn unfollow_artist_by_music_brainz_id<'life0, 'async_trait>(&'life0 self, music_brainz_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IReleaseService", "unfollowArtistByMusicBrainzId", &music_brainz_id).await
        })
    }
    fn get_followed_artists<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<FollowedArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IReleaseService", "getFollowedArtists", &()).await
        })
    }
    fn get_recent_releases<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<RecentRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IReleaseServiceGetRecentReleasesArgs { page, page_size };
            self.call("IReleaseService", "getRecentReleases", &args).await
        })
    }
    fn get_artist_recent_releases<'life0, 'async_trait>(&'life0 self, artist_id: PlatformUUID, page: i32, page_size: i32, include_hidden: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<RecentRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IReleaseServiceGetArtistRecentReleasesArgs { artist_id, page, page_size, include_hidden };
            self.call("IReleaseService", "getArtistRecentReleases", &args).await
        })
    }
    fn get_recent_releases_by_music_brainz_id<'life0, 'async_trait>(&'life0 self, music_brainz_id: PlatformUUID, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<RecentRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IReleaseServiceGetRecentReleasesByMusicBrainzIdArgs { music_brainz_id, page, page_size };
            self.call("IReleaseService", "getRecentReleasesByMusicBrainzId", &args).await
        })
    }
    fn get_release_image<'life0, 'async_trait>(&'life0 self, release_id: PlatformUUID, size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Option<serde_bytes::ByteBuf>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IReleaseServiceGetReleaseImageArgs { release_id, size };
            self.call("IReleaseService", "getReleaseImage", &args).await
        })
    }
    fn refresh_recent_release<'life0, 'async_trait>(&'life0 self, release_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IReleaseService", "refreshRecentRelease", &release_id).await
        })
    }
    fn set_release_hidden<'life0, 'async_trait>(&'life0 self, release_id: PlatformUUID, hidden: bool, include_related: bool) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IReleaseServiceSetReleaseHiddenArgs { release_id, hidden, include_related };
            self.call("IReleaseService", "setReleaseHidden", &args).await
        })
    }
    fn confirm_release<'life0, 'async_trait>(&'life0 self, release_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<RecentRelease, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IReleaseService", "confirmRelease", &release_id).await
        })
    }
}
impl IRemoteControlService for RpcClient {
    fn report_status<'life0, 'async_trait>(&'life0 self, status: RemotePlaybackStatus) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteControlService", "reportStatus", &status).await
        })
    }
    fn get_status<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<RemotePlaybackStatus>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteControlService", "getStatus", &session_id).await
        })
    }
    fn observe_status(&self, session_id: PlatformUUID) -> RpcStream<RemotePlaybackStatus> {
        self.subscribe("IRemoteControlService", "observeStatus", &session_id)
    }
    fn send_command<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID, command: PlaybackCommand) -> Pin<Box<dyn std::future::Future<Output = Result<ClientRequestStatus, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRemoteControlServiceSendCommandArgs { session_id, command };
            self.call("IRemoteControlService", "sendCommand", &args).await
        })
    }
}
impl IRemoteMirrorService for RpcClient {
    fn get_remote_stats<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<ServerStats, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteMirrorService", "getRemoteStats", &config).await
        })
    }
    fn start_mirror<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteMirrorService", "startMirror", &config).await
        })
    }
    fn stop_mirror<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteMirrorService", "stopMirror", &()).await
        })
    }
    fn reset_mirror<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteMirrorService", "resetMirror", &()).await
        })
    }
    fn get_active_mirror_progress(&self, ) -> RpcStream<MirrorProgress> {
        self.subscribe("IRemoteMirrorService", "getActiveMirrorProgress", &())
    }
    fn get_remote_users<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteMirrorService", "getRemoteUsers", &config).await
        })
    }
    fn get_remote_playlists<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Playlist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteMirrorService", "getRemotePlaylists", &config).await
        })
    }
    fn get_remote_user_playlists<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteMirrorService", "getRemoteUserPlaylists", &config).await
        })
    }
    fn get_proxy_instances<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ProxyInstanceInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRemoteMirrorService", "getProxyInstances", &config).await
        })
    }
    fn get_remote_image_data<'life0, 'async_trait>(&'life0 self, config: RemoteServerConfig, image_id: PlatformUUID, size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Option<serde_bytes::ByteBuf>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRemoteMirrorServiceGetRemoteImageDataArgs { config, image_id, size };
            self.call("IRemoteMirrorService", "getRemoteImageData", &args).await
        })
    }
}
impl IRpcMetricsService for RpcClient {
    fn lifetime_totals<'life0, 'async_trait>(&'life0 self, limit: i32, username: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<RpcCallTotal>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRpcMetricsServiceLifetimeTotalsArgs { limit, username };
            self.call("IRpcMetricsService", "lifetimeTotals", &args).await
        })
    }
    fn time_series<'life0, 'async_trait>(&'life0 self, service: String, method: String, since_millis: i64) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<RpcCallStat>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IRpcMetricsServiceTimeSeriesArgs { service, method, since_millis };
            self.call("IRpcMetricsService", "timeSeries", &args).await
        })
    }
    fn recent_events<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<RpcCallEvent>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IRpcMetricsService", "recentEvents", &limit).await
        })
    }
}
impl IScheduledTaskConfigurationService for RpcClient {
    fn get_configurations<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<TaskConfiguration>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScheduledTaskConfigurationService", "getConfigurations", &()).await
        })
    }
    fn update_configuration<'life0, 'async_trait>(&'life0 self, configuration: TaskConfiguration) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScheduledTaskConfigurationService", "updateConfiguration", &configuration).await
        })
    }
    fn observe_configurations(&self, ) -> RpcStream<Vec<TaskConfiguration>> {
        self.subscribe("IScheduledTaskConfigurationService", "observeConfigurations", &())
    }
    fn trigger_task<'life0, 'async_trait>(&'life0 self, key: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScheduledTaskConfigurationService", "triggerTask", &key).await
        })
    }
    fn get_task_overview<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<TaskOverview>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScheduledTaskConfigurationService", "getTaskOverview", &()).await
        })
    }
    fn observe_task_overview(&self, ) -> RpcStream<Vec<TaskOverview>> {
        self.subscribe("IScheduledTaskConfigurationService", "observeTaskOverview", &())
    }
    fn cancel_task<'life0, 'async_trait>(&'life0 self, key: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScheduledTaskConfigurationService", "cancelTask", &key).await
        })
    }
}
impl IScheduledTaskLogService for RpcClient {
    fn get_grouped_logs<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Vec<ScheduledTaskLog>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScheduledTaskLogService", "getGroupedLogs", &()).await
        })
    }
    fn observe_grouped_logs(&self, ) -> RpcStream<std::collections::HashMap<String, Vec<ScheduledTaskLog>>> {
        self.subscribe("IScheduledTaskLogService", "observeGroupedLogs", &())
    }
    fn get_health_report<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<AdminHealthReport, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScheduledTaskLogService", "getHealthReport", &()).await
        })
    }
}
impl IScrobbleService for RpcClient {
    fn now_playing<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScrobbleService", "nowPlaying", &song_id).await
        })
    }
    fn report_playback<'life0, 'async_trait>(&'life0 self, report: PlaybackReport) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScrobbleService", "reportPlayback", &report).await
        })
    }
    fn clear_now_playing<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScrobbleService", "clearNowPlaying", &()).await
        })
    }
    fn listened<'life0, 'async_trait>(&'life0 self, request: ScrobbleRequest) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScrobbleService", "listened", &request).await
        })
    }
    fn recent_listens<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<RecentListens, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScrobbleService", "recentListens", &limit).await
        })
    }
    fn recent_artists<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ListenedArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScrobbleService", "recentArtists", &limit).await
        })
    }
    fn recent_albums<'life0, 'async_trait>(&'life0 self, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ListenedAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IScrobbleService", "recentAlbums", &limit).await
        })
    }
}
impl IServerStatsService for RpcClient {
    fn get_stats<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ServerStats, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IServerStatsService", "getStats", &()).await
        })
    }
    fn health<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IServerStatsService", "health", &()).await
        })
    }
    fn get_proxy_info<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<ProxyInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IServerStatsService", "getProxyInfo", &()).await
        })
    }
}
impl ISessionService for RpcClient {
    fn deactivate_session<'life0, 'async_trait>(&'life0 self, session_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISessionService", "deactivateSession", &session_id).await
        })
    }
    fn get_sessions<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Session>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISessionService", "getSessions", &()).await
        })
    }
}
impl ISongService for RpcClient {
    fn set_like_level<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, level: LikeLevel) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceSetLikeLevelArgs { id, level };
            self.call("ISongService", "setLikeLevel", &args).await
        })
    }
    fn set_lyrics<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, lyrics: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceSetLyricsArgs { id, lyrics };
            self.call("ISongService", "setLyrics", &args).await
        })
    }
    fn set_artists<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, artist_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceSetArtistsArgs { id, artist_ids };
            self.call("ISongService", "setArtists", &args).await
        })
    }
    fn update_song<'life0, 'async_trait>(&'life0 self, song: Song) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "updateSong", &song).await
        })
    }
    fn set_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, music_brainz_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceSetMusicBrainzIdArgs { id, music_brainz_id };
            self.call("ISongService", "setMusicBrainzId", &args).await
        })
    }
    fn fetch_music_brainz_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "fetchMusicBrainzId", &id).await
        })
    }
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "byId", &id).await
        })
    }
    fn by_music_brainz_id<'life0, 'async_trait>(&'life0 self, music_brainz_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "byMusicBrainzId", &music_brainz_id).await
        })
    }
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "byIds", &ids).await
        })
    }
    fn by_title<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, title: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceByTitleArgs { page, page_size, title };
            self.call("ISongService", "byTitle", &args).await
        })
    }
    fn by_artist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, artist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceByArtistArgs { page, page_size, artist_id };
            self.call("ISongService", "byArtist", &args).await
        })
    }
    fn liked_by_artist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, artist_id: PlatformUUID, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceLikedByArtistArgs { page, page_size, artist_id, explicit };
            self.call("ISongService", "likedByArtist", &args).await
        })
    }
    fn by_album<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, album_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceByAlbumArgs { page, page_size, album_id };
            self.call("ISongService", "byAlbum", &args).await
        })
    }
    fn by_playlist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, playlist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceByPlaylistArgs { page, page_size, playlist_id };
            self.call("ISongService", "byPlaylist", &args).await
        })
    }
    fn by_user_playlist<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, playlist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceByUserPlaylistArgs { page, page_size, playlist_id };
            self.call("ISongService", "byUserPlaylist", &args).await
        })
    }
    fn by_original_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PrefixedId>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "byOriginalIds", &ids).await
        })
    }
    fn by_original_urls<'life0, 'async_trait>(&'life0 self, urls: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Option<UserSong>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "byOriginalUrls", &urls).await
        })
    }
    fn by_original_tracks<'life0, 'async_trait>(&'life0 self, tracks: Vec<Track>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "byOriginalTracks", &tracks).await
        })
    }
    fn liked_songs<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceLikedSongsArgs { page, page_size, explicit };
            self.call("ISongService", "likedSongs", &args).await
        })
    }
    fn super_liked_songs<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceSuperLikedSongsArgs { page, page_size, explicit };
            self.call("ISongService", "superLikedSongs", &args).await
        })
    }
    fn export_favourites_as_csv<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<String, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "exportFavouritesAsCsv", &()).await
        })
    }
    fn all_songs<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, explicit: bool, tags: Vec<SongTag>, exclude_tags: Vec<SongTag>, title_tags: Vec<TitleTagKind>, exclude_title_tags: Vec<TitleTagKind>) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceAllSongsArgs { page, page_size, explicit, tags, exclude_tags, title_tags, exclude_title_tags };
            self.call("ISongService", "allSongs", &args).await
        })
    }
    fn by_color<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, color: i32, range: i32, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceByColorArgs { page, page_size, color, range, explicit };
            self.call("ISongService", "byColor", &args).await
        })
    }
    fn delete_songs<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "deleteSongs", &ids).await
        })
    }
    fn ranked_search<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String, explicit: bool, liked: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceRankedSearchArgs { page, page_size, query, explicit, liked };
            self.call("ISongService", "rankedSearch", &args).await
        })
    }
    fn search_by_lyrics<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32, query: String, explicit: bool) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceSearchByLyricsArgs { page, page_size, query, explicit };
            self.call("ISongService", "searchByLyrics", &args).await
        })
    }
    fn stream_song(&self, id: PlatformUUID, offset: i64, chunk_size: i32) -> RpcStream<serde_bytes::ByteBuf> {
        let args = ISongServiceStreamSongArgs { id, offset, chunk_size };
        self.subscribe("ISongService", "streamSong", &args)
    }
    fn download_song(&self, id: PlatformUUID, quality: i32, offset: i64, chunk_size: i32, force: bool, format: AudioFormat) -> RpcStream<serde_bytes::ByteBuf> {
        let args = ISongServiceDownloadSongArgs { id, quality, offset, chunk_size, force, format };
        self.subscribe("ISongService", "downloadSong", &args)
    }
    fn get_stream_size<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "getStreamSize", &id).await
        })
    }
    fn stream_song_atmos(&self, id: PlatformUUID, offset: i64, chunk_size: i32) -> RpcStream<serde_bytes::ByteBuf> {
        let args = ISongServiceStreamSongAtmosArgs { id, offset, chunk_size };
        self.subscribe("ISongService", "streamSongAtmos", &args)
    }
    fn get_atmos_stream_size<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "getAtmosStreamSize", &id).await
        })
    }
    fn get_download_size<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, quality: i32, force: bool, format: AudioFormat) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceGetDownloadSizeArgs { id, quality, force, format };
            self.call("ISongService", "getDownloadSize", &args).await
        })
    }
    fn get_download_sizes<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>, quality: i32, format: AudioFormat) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<SongDownloadSize>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceGetDownloadSizesArgs { ids, quality, format };
            self.call("ISongService", "getDownloadSizes", &args).await
        })
    }
    fn all_song_ids(&self, explicit: bool, tags: Vec<SongTag>, exclude_tags: Vec<SongTag>, title_tags: Vec<TitleTagKind>, exclude_title_tags: Vec<TitleTagKind>) -> RpcStream<PlatformUUID> {
        let args = ISongServiceAllSongIdsArgs { explicit, tags, exclude_tags, title_tags, exclude_title_tags };
        self.subscribe("ISongService", "allSongIds", &args)
    }
    fn liked_song_ids(&self, explicit: bool) -> RpcStream<PlatformUUID> {
        self.subscribe("ISongService", "likedSongIds", &explicit)
    }
    fn super_liked_song_ids(&self, explicit: bool) -> RpcStream<PlatformUUID> {
        self.subscribe("ISongService", "superLikedSongIds", &explicit)
    }
    fn song_ids_by_artist(&self, artist_id: PlatformUUID) -> RpcStream<PlatformUUID> {
        self.subscribe("ISongService", "songIdsByArtist", &artist_id)
    }
    fn song_ids_by_album(&self, album_id: PlatformUUID) -> RpcStream<PlatformUUID> {
        self.subscribe("ISongService", "songIdsByAlbum", &album_id)
    }
    fn song_ids_by_playlist(&self, playlist_id: PlatformUUID) -> RpcStream<PlatformUUID> {
        self.subscribe("ISongService", "songIdsByPlaylist", &playlist_id)
    }
    fn song_ids_by_user_playlist(&self, playlist_id: PlatformUUID) -> RpcStream<PlatformUUID> {
        self.subscribe("ISongService", "songIdsByUserPlaylist", &playlist_id)
    }
    fn move_songs<'life0, 'async_trait>(&'life0 self, old_path: String, new_path: String, original_id_prefix: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ISongServiceMoveSongsArgs { old_path, new_path, original_id_prefix };
            self.call("ISongService", "moveSongs", &args).await
        })
    }
    fn extended_metadata<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SongExtendedMetadata>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISongService", "extendedMetadata", &id).await
        })
    }
}
impl IStorageService for RpcClient {
    fn get_total_storage<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<i64, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IStorageService", "getTotalStorage", &()).await
        })
    }
}
impl ISubsonicCredentialService for RpcClient {
    fn get_subsonic_credential<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<SubsonicCredentialInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISubsonicCredentialService", "getSubsonicCredential", &()).await
        })
    }
    fn regenerate_subsonic_credential<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<SubsonicCredentialInfo, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISubsonicCredentialService", "regenerateSubsonicCredential", &()).await
        })
    }
    fn revoke_subsonic_credential<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ISubsonicCredentialService", "revokeSubsonicCredential", &()).await
        })
    }
}
impl ISyncService for RpcClient {
}
impl ITimecodeTagService for RpcClient {
    fn create_tag<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, tag_type: TimecodeTagType, text: String, timestamp_ms: i64, end_ms: Option<i64>, action: TimecodeTagAction, fade: bool) -> Pin<Box<dyn std::future::Future<Output = Result<TimecodeTag, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ITimecodeTagServiceCreateTagArgs { song_id, tag_type, text, timestamp_ms, end_ms, action, fade };
            self.call("ITimecodeTagService", "createTag", &args).await
        })
    }
    fn get_tags<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<TimecodeTag>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ITimecodeTagService", "getTags", &song_id).await
        })
    }
    fn update_tag<'life0, 'async_trait>(&'life0 self, tag_id: PlatformUUID, tag_type: TimecodeTagType, text: String, timestamp_ms: i64, end_ms: Option<i64>, action: Option<TimecodeTagAction>, fade: Option<bool>) -> Pin<Box<dyn std::future::Future<Output = Result<TimecodeTag, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ITimecodeTagServiceUpdateTagArgs { tag_id, tag_type, text, timestamp_ms, end_ms, action, fade };
            self.call("ITimecodeTagService", "updateTag", &args).await
        })
    }
    fn delete_tag<'life0, 'async_trait>(&'life0 self, tag_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("ITimecodeTagService", "deleteTag", &tag_id).await
        })
    }
    fn replace_tags<'life0, 'async_trait>(&'life0 self, song_id: PlatformUUID, tags: Vec<TimecodeTagInput>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<TimecodeTag>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ITimecodeTagServiceReplaceTagsArgs { song_id, tags };
            self.call("ITimecodeTagService", "replaceTags", &args).await
        })
    }
    fn list_tags<'life0, 'async_trait>(&'life0 self, tag_type: Option<TimecodeTagType>, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<TimecodeTag>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ITimecodeTagServiceListTagsArgs { tag_type, page, page_size };
            self.call("ITimecodeTagService", "listTags", &args).await
        })
    }
}
impl IUiService for RpcClient {
    fn list_contributions<'life0, 'async_trait>(&'life0 self, kind: Option<UiContributionKind>, slot: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiContributionInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUiServiceListContributionsArgs { kind, slot };
            self.call("IUiService", "listContributions", &args).await
        })
    }
    fn render_slot<'life0, 'async_trait>(&'life0 self, slot: String, context: UiContext) -> Pin<Box<dyn std::future::Future<Output = Result<UiSlotRender, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUiServiceRenderSlotArgs { slot, context };
            self.call("IUiService", "renderSlot", &args).await
        })
    }
    fn render<'life0, 'async_trait>(&'life0 self, contribution_id: String, context: UiContext) -> Pin<Box<dyn std::future::Future<Output = Result<UiRender, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUiServiceRenderArgs { contribution_id, context };
            self.call("IUiService", "render", &args).await
        })
    }
    fn subscribe(&self, contribution_id: String, entity_id: Option<PlatformUUID>) -> RpcStream<UiRender> {
        let args = IUiServiceSubscribeArgs { contribution_id, entity_id };
        self.subscribe("IUiService", "subscribe", &args)
    }
    fn subscribe_live(&self, contribution_id: String, key: String, entity_id: Option<PlatformUUID>) -> RpcStream<UiLiveUpdate> {
        let args = IUiServiceSubscribeLiveArgs { contribution_id, key, entity_id };
        self.subscribe("IUiService", "subscribeLive", &args)
    }
    fn subscribe_with_context(&self, contribution_id: String, context: UiContext) -> RpcStream<UiRender> {
        let args = IUiServiceSubscribeWithContextArgs { contribution_id, context };
        self.subscribe("IUiService", "subscribeWithContext", &args)
    }
    fn subscribe_live_with_context(&self, contribution_id: String, key: String, context: UiContext) -> RpcStream<UiLiveUpdate> {
        let args = IUiServiceSubscribeLiveWithContextArgs { contribution_id, key, context };
        self.subscribe("IUiService", "subscribeLiveWithContext", &args)
    }
    fn invoke<'life0, 'async_trait>(&'life0 self, contribution_id: String, action_id: String, payload: UiInvokePayload) -> Pin<Box<dyn std::future::Future<Output = Result<UiInvokeResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUiServiceInvokeArgs { contribution_id, action_id, payload };
            self.call("IUiService", "invoke", &args).await
        })
    }
    fn search<'life0, 'async_trait>(&'life0 self, contribution_id: String, key: String, query: String, context: UiContext) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiOption>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUiServiceSearchArgs { contribution_id, key, query, context };
            self.call("IUiService", "search", &args).await
        })
    }
    fn dispatch_hook<'life0, 'async_trait>(&'life0 self, event: UiHookEvent) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiHookHandler>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUiService", "dispatchHook", &event).await
        })
    }
    fn list_hook_handlers<'life0, 'async_trait>(&'life0 self, kind: Option<UiHookKind>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiHookHandlerInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUiService", "listHookHandlers", &kind).await
        })
    }
    fn intake<'life0, 'async_trait>(&'life0 self, items: Vec<IntakeItem>, resolver_id: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<UiIntakeResult, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUiServiceIntakeArgs { items, resolver_id };
            self.call("IUiService", "intake", &args).await
        })
    }
    fn resolve_intake<'life0, 'async_trait>(&'life0 self, items: Vec<IntakeItem>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UiHookHandler>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUiService", "resolveIntake", &items).await
        })
    }
    fn get_home_cards<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<UiHomeLayout, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUiService", "getHomeCards", &()).await
        })
    }
    fn set_home_card_pinned<'life0, 'async_trait>(&'life0 self, contribution_id: String, pinned: bool) -> Pin<Box<dyn std::future::Future<Output = Result<UiHomeLayout, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUiServiceSetHomeCardPinnedArgs { contribution_id, pinned };
            self.call("IUiService", "setHomeCardPinned", &args).await
        })
    }
    fn set_home_card_order<'life0, 'async_trait>(&'life0 self, contribution_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<UiHomeLayout, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUiService", "setHomeCardOrder", &contribution_ids).await
        })
    }
}
impl IUserPlaylistBackupService for RpcClient {
    fn create_backup<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserPlaylistBackupService", "createBackup", &()).await
        })
    }
    fn list_backups<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<BackupInfo>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserPlaylistBackupService", "listBackups", &()).await
        })
    }
    fn restore_backup<'life0, 'async_trait>(&'life0 self, file_name: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserPlaylistBackupService", "restoreBackup", &file_name).await
        })
    }
    fn get_backup_content<'life0, 'async_trait>(&'life0 self, file_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserPlaylistBackup>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserPlaylistBackupService", "getBackupContent", &file_name).await
        })
    }
    fn delete_backup<'life0, 'async_trait>(&'life0 self, file_name: String) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserPlaylistBackupService", "deleteBackup", &file_name).await
        })
    }
}
impl IUserPlaylistService for RpcClient {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserPlaylistService", "byId", &id).await
        })
    }
    fn by_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserPlaylistService", "byIds", &ids).await
        })
    }
    fn ranked_search<'life0, 'async_trait>(&'life0 self, creator: Option<PlatformUUID>, page: i32, page_size: i32, query: String) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceRankedSearchArgs { creator, page, page_size, query };
            self.call("IUserPlaylistService", "rankedSearch", &args).await
        })
    }
    fn all_playlists<'life0, 'async_trait>(&'life0 self, creator: Option<PlatformUUID>, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceAllPlaylistsArgs { creator, page, page_size };
            self.call("IUserPlaylistService", "allPlaylists", &args).await
        })
    }
    fn by_color<'life0, 'async_trait>(&'life0 self, creator: Option<PlatformUUID>, page: i32, page_size: i32, color: i32, range: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceByColorArgs { creator, page, page_size, color, range };
            self.call("IUserPlaylistService", "byColor", &args).await
        })
    }
    fn delete<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserPlaylistService", "delete", &id).await
        })
    }
    fn get_or_add_playlist<'life0, 'async_trait>(&'life0 self, user_id: PlatformUUID, custom_identifier: Option<String>, playlist: InsertablePlaylist) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceGetOrAddPlaylistArgs { user_id, custom_identifier, playlist };
            self.call("IUserPlaylistService", "getOrAddPlaylist", &args).await
        })
    }
    fn add_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, song_ids: Vec<(i64, PlatformUUID)>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceAddToPlaylistArgs { id, song_ids };
            self.call("IUserPlaylistService", "addToPlaylist", &args).await
        })
    }
    fn add_songs_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, song_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceAddSongsToPlaylistArgs { id, song_ids };
            self.call("IUserPlaylistService", "addSongsToPlaylist", &args).await
        })
    }
    fn add_album_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, album_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceAddAlbumToPlaylistArgs { id, album_id };
            self.call("IUserPlaylistService", "addAlbumToPlaylist", &args).await
        })
    }
    fn add_playlist_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, source_playlist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceAddPlaylistToPlaylistArgs { id, source_playlist_id };
            self.call("IUserPlaylistService", "addPlaylistToPlaylist", &args).await
        })
    }
    fn add_user_playlist_to_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, source_playlist_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceAddUserPlaylistToPlaylistArgs { id, source_playlist_id };
            self.call("IUserPlaylistService", "addUserPlaylistToPlaylist", &args).await
        })
    }
    fn remove_from_playlist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, song_ids: Vec<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<i32, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceRemoveFromPlaylistArgs { id, song_ids };
            self.call("IUserPlaylistService", "removeFromPlaylist", &args).await
        })
    }
    fn set_playlist_image<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, image_id: Option<PlatformUUID>) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceSetPlaylistImageArgs { id, image_id };
            self.call("IUserPlaylistService", "setPlaylistImage", &args).await
        })
    }
    fn create_playlist_from_artists<'life0, 'async_trait>(&'life0 self, user_id: PlatformUUID, name: String, artist_ids: Vec<PlatformUUID>, max_songs_per_artist: i32, sort_strategy: ArtistPlaylistSortStrategy) -> Pin<Box<dyn std::future::Future<Output = Result<PlatformUUID, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceCreatePlaylistFromArtistsArgs { user_id, name, artist_ids, max_songs_per_artist, sort_strategy };
            self.call("IUserPlaylistService", "createPlaylistFromArtists", &args).await
        })
    }
    fn set_public<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, is_public: bool) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceSetPublicArgs { id, is_public };
            self.call("IUserPlaylistService", "setPublic", &args).await
        })
    }
    fn set_share<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, user_id: PlatformUUID, access: PlaylistAccess) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceSetShareArgs { id, user_id, access };
            self.call("IUserPlaylistService", "setShare", &args).await
        })
    }
    fn remove_share<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, user_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceRemoveShareArgs { id, user_id };
            self.call("IUserPlaylistService", "removeShare", &args).await
        })
    }
    fn shared_playlists<'life0, 'async_trait>(&'life0 self, page: i32, page_size: i32) -> Pin<Box<dyn std::future::Future<Output = Result<PaginatedResponse<UserPlaylist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceSharedPlaylistsArgs { page, page_size };
            self.call("IUserPlaylistService", "sharedPlaylists", &args).await
        })
    }
    fn transfer_ownership<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, new_owner_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserPlaylistServiceTransferOwnershipArgs { id, new_owner_id };
            self.call("IUserPlaylistService", "transferOwnership", &args).await
        })
    }
}
impl IUserService for RpcClient {
    fn by_id<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserService", "byId", &id).await
        })
    }
    fn by_username<'life0, 'async_trait>(&'life0 self, username: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserService", "byUsername", &username).await
        })
    }
    fn me<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<User, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserService", "me", &()).await
        })
    }
    fn all_users<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserService", "allUsers", &()).await
        })
    }
    fn all_profiles<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<UserProfile>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserService", "allProfiles", &()).await
        })
    }
    fn set_profile_image<'life0, 'async_trait>(&'life0 self, bytes: serde_bytes::ByteBuf) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserService", "setProfileImage", &serde_bytes::Bytes::new(&bytes)).await
        })
    }
    fn set_display_name<'life0, 'async_trait>(&'life0 self, name: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IUserService", "setDisplayName", &name).await
        })
    }
    fn set_capabilities<'life0, 'async_trait>(&'life0 self, id: PlatformUUID, capabilities: Vec<UserCapability>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserServiceSetCapabilitiesArgs { id, capabilities };
            self.call("IUserService", "setCapabilities", &args).await
        })
    }
    fn create_user<'life0, 'async_trait>(&'life0 self, user: AuthenticationRequest, is_admin: bool, capabilities: Vec<UserCapability>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<User>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IUserServiceCreateUserArgs { user, is_admin, capabilities };
            self.call("IUserService", "createUser", &args).await
        })
    }
}
impl IImportService for RpcClient {
    fn logs(&self, ) -> RpcStream<LogLine> {
        self.subscribe("IImportService", "logs", &())
    }
    fn current_import<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Option<ImportQueueEntry>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "currentImport", &()).await
        })
    }
    fn import_queue<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ImportQueueEntry>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "importQueue", &()).await
        })
    }
    fn finished_imports<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<FinishedImportQueueEntry>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "finishedImports", &()).await
        })
    }
    fn sync_favourites_available<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "syncFavouritesAvailable", &()).await
        })
    }
    fn sync_favourites<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "syncFavourites", &()).await
        })
    }
    fn import_ids<'life0, 'async_trait>(&'life0 self, ids: Vec<PrefixedId>, r#type: Type, importer: Option<ImportBackend>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IImportServiceImportIdsArgs { ids, r#type, importer };
            self.call("IImportService", "importIds", &args).await
        })
    }
    fn import_urls<'life0, 'async_trait>(&'life0 self, urls: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "importUrls", &urls).await
        })
    }
    fn get_importer_for_url<'life0, 'async_trait>(&'life0 self, url: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<ImportBackend>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "getImporterForUrl", &url).await
        })
    }
    fn exists_by_original_id<'life0, 'async_trait>(&'life0 self, id: PrefixedId, r#type: Type) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IImportServiceExistsByOriginalIdArgs { id, r#type };
            self.call("IImportService", "existsByOriginalId", &args).await
        })
    }
    fn set_import_service<'life0, 'async_trait>(&'life0 self, service: ImportBackend) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "setImportService", &service).await
        })
    }
    fn get_import_service<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<ImportBackend, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "getImportService", &()).await
        })
    }
    fn all_import_services<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ImportBackend>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "allImportServices", &()).await
        })
    }
    fn get_importer_capabilities<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Vec<ImporterCapability>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "getImporterCapabilities", &()).await
        })
    }
    fn set_import_credentials<'life0, 'async_trait>(&'life0 self, backend: ImportBackend, credentials: ImporterCredentials) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IImportServiceSetImportCredentialsArgs { backend, credentials };
            self.call("IImportService", "setImportCredentials", &args).await
        })
    }
    fn import_authorized<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "importAuthorized", &()).await
        })
    }
    fn import_login(&self, ) -> RpcStream<String> {
        self.subscribe("IImportService", "importLogin", &())
    }
    fn tidal_sync_authorized<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "tidalSyncAuthorized", &()).await
        })
    }
    fn get_auth_url<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<String, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "getAuthUrl", &()).await
        })
    }
    fn kill_all_child_processes<'life0, 'async_trait>(&'life0 self, ) -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IImportService", "killAllChildProcesses", &()).await
        })
    }
    fn search<'life0, 'async_trait>(&'life0 self, query: Option<String>, title: Option<String>, artist: Option<String>, count: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ImportSong>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IImportServiceSearchArgs { query, title, artist, count };
            self.call("IImportService", "search", &args).await
        })
    }
    fn search_albums<'life0, 'async_trait>(&'life0 self, query: Option<String>, title: Option<String>, artist: Option<String>, count: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<ImportAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IImportServiceSearchAlbumsArgs { query, title, artist, count };
            self.call("IImportService", "searchAlbums", &args).await
        })
    }
}
impl ILinkResolverService for RpcClient {
    fn resolve_platform_links<'life0, 'async_trait>(&'life0 self, urls: Vec<String>, isrc: Option<String>, upc: Option<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = ILinkResolverServiceResolvePlatformLinksArgs { urls, isrc, upc };
            self.call("ILinkResolverService", "resolvePlatformLinks", &args).await
        })
    }
}
impl IMetadataService for RpcClient {
    fn get_supported_features<'life0, 'async_trait>(&'life0 self, r#type: MetadataType) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Feature>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IMetadataService", "getSupportedFeatures", &r#type).await
        })
    }
    fn all_metadata_types<'life0, 'async_trait>(&'life0 self, features: Vec<Feature>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<MetadataType>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IMetadataService", "allMetadataTypes", &features).await
        })
    }
    fn search_artists<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, query: String, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceSearchArtistsArgs { r#type, query, limit };
            self.call("IMetadataService", "searchArtists", &args).await
        })
    }
    fn search<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, query: String, limit: i32) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceSearchArgs { r#type, query, limit };
            self.call("IMetadataService", "search", &args).await
        })
    }
    fn search_albums<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, query: String, limit: i32, include_tracks: bool) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceSearchAlbumsArgs { r#type, query, limit, include_tracks };
            self.call("IMetadataService", "searchAlbums", &args).await
        })
    }
    fn get_album_id_by_track_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, track_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetAlbumIdByTrackIdArgs { r#type, track_id };
            self.call("IMetadataService", "getAlbumIdByTrackId", &args).await
        })
    }
    fn get_image_url_by_album_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, album_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetImageUrlByAlbumIdArgs { r#type, album_id };
            self.call("IMetadataService", "getImageUrlByAlbumId", &args).await
        })
    }
    fn get_artist_by_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<IMetadataServiceArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetArtistByMbIdArgs { r#type, mb_id };
            self.call("IMetadataService", "getArtistByMbId", &args).await
        })
    }
    fn get_album_by_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<IMetadataServiceAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetAlbumByMbIdArgs { r#type, mb_id };
            self.call("IMetadataService", "getAlbumByMbId", &args).await
        })
    }
    fn get_track_by_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetTrackByMbIdArgs { r#type, mb_id };
            self.call("IMetadataService", "getTrackByMbId", &args).await
        })
    }
    fn get_image_url_by_artist_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetImageUrlByArtistMbIdArgs { r#type, mb_id };
            self.call("IMetadataService", "getImageUrlByArtistMbId", &args).await
        })
    }
    fn get_image_url_by_album_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetImageUrlByAlbumMbIdArgs { r#type, mb_id };
            self.call("IMetadataService", "getImageUrlByAlbumMbId", &args).await
        })
    }
    fn get_image_url_by_track_mb_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, mb_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceImage>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetImageUrlByTrackMbIdArgs { r#type, mb_id };
            self.call("IMetadataService", "getImageUrlByTrackMbId", &args).await
        })
    }
    fn get_image_urls_by_album_ids<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, album_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<std::collections::HashMap<String, Vec<IMetadataServiceImage>>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetImageUrlsByAlbumIdsArgs { r#type, album_ids };
            self.call("IMetadataService", "getImageUrlsByAlbumIds", &args).await
        })
    }
    fn get_image_url_by_image_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, image_id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<String>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetImageUrlByImageIdArgs { r#type, image_id };
            self.call("IMetadataService", "getImageUrlByImageId", &args).await
        })
    }
    fn get_track_by_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, track_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetTrackByIdArgs { r#type, track_id };
            self.call("IMetadataService", "getTrackById", &args).await
        })
    }
    fn get_track_by_isrc<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, isrc: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetTrackByIsrcArgs { r#type, isrc };
            self.call("IMetadataService", "getTrackByIsrc", &args).await
        })
    }
    fn get_tracks_by_ids<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, track_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<Track>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetTracksByIdsArgs { r#type, track_ids };
            self.call("IMetadataService", "getTracksByIds", &args).await
        })
    }
    fn get_albums_by_ids<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, album_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetAlbumsByIdsArgs { r#type, album_ids };
            self.call("IMetadataService", "getAlbumsByIds", &args).await
        })
    }
    fn get_album_by_barcode<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, barcode: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<IMetadataServiceAlbum>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetAlbumByBarcodeArgs { r#type, barcode };
            self.call("IMetadataService", "getAlbumByBarcode", &args).await
        })
    }
    fn album_exists_by_id<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, album_id: String) -> Pin<Box<dyn std::future::Future<Output = Result<bool, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceAlbumExistsByIdArgs { r#type, album_id };
            self.call("IMetadataService", "albumExistsById", &args).await
        })
    }
    fn get_artists_by_ids<'life0, 'async_trait>(&'life0 self, r#type: MetadataType, artist_ids: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<IMetadataServiceArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMetadataServiceGetArtistsByIdsArgs { r#type, artist_ids };
            self.call("IMetadataService", "getArtistsByIds", &args).await
        })
    }
}
impl IMusicBrainzService for RpcClient {
    fn get_artist<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzArtist>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IMusicBrainzService", "getArtist", &id).await
        })
    }
    fn get_recording<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRecording>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IMusicBrainzService", "getRecording", &id).await
        })
    }
    fn get_recording_by_isrc<'life0, 'async_trait>(&'life0 self, isrc: String) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRecording>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IMusicBrainzService", "getRecordingByIsrc", &isrc).await
        })
    }
    fn get_release<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IMusicBrainzService", "getRelease", &id).await
        })
    }
    fn get_release_group<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzReleaseGroup>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IMusicBrainzService", "getReleaseGroup", &id).await
        })
    }
    fn search_recording<'life0, 'async_trait>(&'life0 self, title: String, artists: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRecording>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMusicBrainzServiceSearchRecordingArgs { title, artists };
            self.call("IMusicBrainzService", "searchRecording", &args).await
        })
    }
    fn search_release<'life0, 'async_trait>(&'life0 self, title: String, artists: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMusicBrainzServiceSearchReleaseArgs { title, artists };
            self.call("IMusicBrainzService", "searchRelease", &args).await
        })
    }
    fn search_release_by_barcode<'life0, 'async_trait>(&'life0 self, barcode: String, artists: Vec<String>) -> Pin<Box<dyn std::future::Future<Output = Result<Option<MusicBrainzRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            let args = IMusicBrainzServiceSearchReleaseByBarcodeArgs { barcode, artists };
            self.call("IMusicBrainzService", "searchReleaseByBarcode", &args).await
        })
    }
    fn get_releases_by_release_group<'life0, 'async_trait>(&'life0 self, id: PlatformUUID) -> Pin<Box<dyn std::future::Future<Output = Result<Vec<MusicBrainzRelease>, String>> + Send + 'async_trait>> where 'life0: 'async_trait, Self: 'async_trait {
        Box::pin(async move {
            self.call("IMusicBrainzService", "getReleasesByReleaseGroup", &id).await
        })
    }
}
