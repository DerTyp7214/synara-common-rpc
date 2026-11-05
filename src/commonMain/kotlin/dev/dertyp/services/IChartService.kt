package dev.dertyp.services

import dev.dertyp.data.AppleChart
import dev.dertyp.data.AppleChartKind
import dev.dertyp.rpc.annotations.RestGet
import dev.dertyp.rpc.annotations.RpcDoc
import dev.dertyp.rpc.annotations.RpcParamDoc
import kotlinx.rpc.annotations.Rpc

@Rpc
@RpcDoc("Charts of popular music.")
interface IChartService {
    @RestGet
    @RpcDoc(
        "Get the current Apple Music chart of the most played songs or albums in a country. " +
            "Every chart entry is returned, entries that are in the library carry the library song or album.",
        errors = ["IllegalArgumentException"]
    )
    suspend fun appleChart(
        @RpcParamDoc("Two-letter country code, for example us or de.") country: String,
        @RpcParamDoc("Whether to get the song chart or the album chart.") kind: AppleChartKind,
        @RpcParamDoc("Maximum number of entries. Clamped to 1..100.") limit: Int = 100,
    ): AppleChart
}
