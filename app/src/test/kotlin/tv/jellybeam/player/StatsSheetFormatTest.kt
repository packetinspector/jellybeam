package tv.jellybeam.player

import tv.jellybeam.i18n.UsLocaleRule
import org.junit.Rule
import tv.jellybeam.i18n.ResourceUiStrings
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.jellybeam_core.MediaStreamInfo
import uniffi.jellybeam_core.MediaStreamKind
import uniffi.jellybeam_core.PlaybackOsdDetail
import uniffi.jellybeam_core.PlayMethodFfi

/** [StatsSheetFormat] is pure Kotlin (docs/jellybeam-osd-handoff §8b) -- exercised directly, no Compose/ViewModel needed. */
class StatsSheetFormatTest {
    private val strings = ResourceUiStrings.default

    @get:Rule
    val usLocale = UsLocaleRule()


    private fun stream(
        streamType: MediaStreamKind,
        codec: String? = null,
        language: String? = null,
        width: Int? = null,
        height: Int? = null,
        channels: Int? = null,
        bitRate: Int? = null,
        isDefault: Boolean = false,
        profile: String? = null,
        sampleRate: Int? = null,
        avgFrameRate: Float? = null,
    ) = MediaStreamInfo(
        index = 0,
        streamType = streamType,
        codec = codec,
        language = language,
        displayTitle = null,
        width = width,
        height = height,
        channels = channels,
        bitRate = bitRate,
        bitDepth = null,
        isDefault = isDefault,
        videoRange = null,
        videoRangeType = null,
        profile = profile,
        sampleRate = sampleRate,
        avgFrameRate = avgFrameRate,
    )

    private fun detail(
        mediaStreams: List<MediaStreamInfo> = emptyList(),
        container: String? = null,
        sizeBytes: Long? = null,
        path: String? = null,
    ) = PlaybackOsdDetail(
        container = container,
        mediaStreams = mediaStreams,
        chapters = emptyList(),
        sizeBytes = sizeBytes,
        path = path,
        trickplay = null,
    )

    private fun liveStats(
        bufferedAheadMs: Long,
        droppedFrames: Long,
        allocatedBufferBytes: Long = 0L,
        bufferCapBytes: Long = 64L * 1024L * 1024L,
        bufferCeilingBytes: Long = 300L * 1024L * 1024L,
        bandwidthBytesPerSecond: Long = 0L,
        state: PlaybackLiveState = PlaybackLiveState.PLAYING,
    ) = PlaybackLiveStats(
        bufferedAheadMs = bufferedAheadMs,
        allocatedBufferBytes = allocatedBufferBytes,
        bufferCapBytes = bufferCapBytes,
        bufferCeilingBytes = bufferCeilingBytes,
        bandwidthBytesPerSecond = bandwidthBytesPerSecond,
        state = state,
        droppedFrames = droppedFrames,
    )

    @Test
    fun `the buffer row shows the allocated bytes against the current cap`() {
        val live = liveStats(
            bufferedAheadMs = 95_000L,
            droppedFrames = 0L,
            allocatedBufferBytes = 100L * 1024L * 1024L,
            bufferCapBytes = 128L * 1024L * 1024L,
        )
        assertEquals("95.0s ahead · 100.0 of 128.0 MiB · heap 300.0", StatsSheetFormat.bufferValue(strings, live))
    }

    /** docs/18 §5.5: under the 15 s minimum only the heap bounds the buffer, so a fast stream can pass the cap. */
    @Test
    fun `a high-bitrate minimum past the cap shows the heap that bounds it`() {
        val live = liveStats(
            bufferedAheadMs = 15_000L,
            droppedFrames = 0L,
            allocatedBufferBytes = 125L * 1024L * 1024L,
            bufferCeilingBytes = 310L * 1024L * 1024L,
        )
        assertEquals("15.0s ahead · 125.0 of 64.0 MiB · heap 310.0", StatsSheetFormat.bufferValue(strings, live))
    }

    @Test
    fun `headline defaults to Direct Play with an accented no-transcode span`() {
        val content = StatsSheetFormat.build(strings, detail(), selectedSubtitleTitle = null, subtitleCount = 0, serverName = null, live = null)
        assertEquals(listOf(StatsSpan("Direct Play · "), StatsSpan("no transcode", accent = true)), content.headline)
    }

    /** docs/12 §5, §17: the picked or delivered audio stream, not the file's default. */
    @Test
    fun `the playing audio stream is named, the default only while it is unknown`() {
        val streams = listOf(1 to true, 2 to false).map { (i, default) ->
            stream(MediaStreamKind.AUDIO, isDefault = default).copy(index = i)
        }
        val d = detail(mediaStreams = streams)
        assertEquals(listOf(2, 1, 1), listOf(2, null, 9).map { playingAudio(d.mediaStreams, it)?.index })
    }

    // docs/18-playback-quality.md §3: "Transcoding · <transcode_reason>" once playMethod flips.
    @Test
    fun `headline reads Transcoding with the reason accented once playMethod is TRANSCODE`() {
        val content = StatsSheetFormat.build(
            strings,
            detail(),
            selectedSubtitleTitle = null,
            subtitleCount = 0,
            serverName = null,
            live = null,
            playMethod = PlayMethodFfi.TRANSCODE,
            transcodeReason = "bitrate above cap",
        )
        assertEquals(listOf(StatsSpan("Transcoding · "), StatsSpan("bitrate above cap", accent = true)), content.headline)
    }

    @Test
    fun `a fully populated detail produces every row in order`() {
        val video = stream(
            MediaStreamKind.VIDEO,
            codec = "hevc",
            profile = "Main 10",
            width = 1920,
            height = 1080,
            bitRate = 12_300_000,
            avgFrameRate = 23.976f,
        )
        val audio = stream(
            MediaStreamKind.AUDIO,
            codec = "eac3",
            language = "eng",
            channels = 6,
            bitRate = 448_000,
            sampleRate = 48_000,
            isDefault = true,
        )
        val d = detail(
            mediaStreams = listOf(video, audio),
            container = "mkv",
            sizeBytes = 1_500_000_000L,
            path = "/media/Show/Show.S01E01.1080p.[Group].mkv",
        )

        val content = StatsSheetFormat.build(
            strings,
            detail = d,
            selectedSubtitleTitle = "English SDH",
            subtitleCount = 3,
            serverName = "example-server",
            live = liveStats(
                bufferedAheadMs = 42_000L,
                allocatedBufferBytes = 32L * 1024L * 1024L,
                bandwidthBytesPerSecond = 2_000_000L,
                droppedFrames = 0L,
            ),
        )

        assertEquals(
            listOf(
                StatsRow("VIDEO", "HEVC · Main 10 · 1920×1080 · 23.976fps · 12.3Mb/s"),
                StatsRow("AUDIO", "EAC3 5.1 · 448kb/s · 48kHz · ENG"),
                StatsRow("SUBTITLES", "English SDH · 3 available"),
                StatsRow("CONTAINER", "MKV · 1.4 GB"),
                StatsRow("SOURCE", "example-server"),
                StatsRow("BUFFER", "42.0s ahead · 32.0 of 64.0 MiB · heap 300.0"),
                StatsRow("NETWORK", "16.00 Mbit/s"),
                StatsRow("HEALTH", "Playing · 0 dropped"),
            ),
            content.rows,
        )
        assertEquals("Show.S01E01.1080p.[Group].mkv", content.fileName)
    }

    @Test
    fun `a sparse detail with no streams, container, server, or live stats only shows Subtitles`() {
        val content = StatsSheetFormat.build(
            strings,
            detail = detail(),
            selectedSubtitleTitle = null,
            subtitleCount = 0,
            serverName = null,
            live = null,
        )
        assertEquals(listOf(StatsRow("SUBTITLES", "Off · 0 available")), content.rows)
        assertNull(content.fileName)
    }

    @Test
    fun `a non-zero subtitle delay is appended to the SUBTITLES row and zero is not`() {
        fun subtitles(delayMs: Long) = StatsSheetFormat.build(
            strings, detail(), "English", 3, null, null, subtitleDelayMs = delayMs,
        ).rows.single { it.label == "SUBTITLES" }.value
        assertEquals("English · 3 available · delay +250 ms", subtitles(250))
        assertEquals("English · 3 available · delay \u2212500 ms", subtitles(-500))
        assertEquals("English · 3 available", subtitles(0))
    }

    @Test
    fun `a null path never produces a file name`() {
        val content = StatsSheetFormat.build(strings, detail(path = null), null, 0, null, null)
        assertNull(content.fileName)
    }

    @Test
    fun `fileName strips the directory using either slash convention`() {
        assertEquals(
            "Movie.mkv",
            StatsSheetFormat.build(strings, detail(path = "/mnt/media/Movie.mkv"), null, 0, null, null).fileName,
        )
        assertEquals(
            "Movie.mkv",
            StatsSheetFormat.build(strings, detail(path = "C:\\media\\Movie.mkv"), null, 0, null, null).fileName,
        )
    }

    @Test
    fun `video row drops missing pieces but keeps the ones that resolve`() {
        val video = stream(MediaStreamKind.VIDEO, codec = "h264", width = 1280, height = 720)
        val content = StatsSheetFormat.build(strings, detail(mediaStreams = listOf(video)), null, 0, null, null)
        assertEquals("H264 · 1280×720", content.rows.first { it.label == "VIDEO" }.value)
    }

    @Test
    fun `video row preserves exact cropped dimensions`() {
        val video = stream(MediaStreamKind.VIDEO, codec = "hevc", width = 1920, height = 960)
        val content = StatsSheetFormat.build(strings, detail(mediaStreams = listOf(video)), null, 0, null, null)
        assertEquals("HEVC · 1920×960", content.rows.first { it.label == "VIDEO" }.value)
    }

    @Test
    fun `video row falls back to a width-derived resolution when height is absent`() {
        val video = stream(MediaStreamKind.VIDEO, codec = "av1", width = 3840, height = null)
        val content = StatsSheetFormat.build(strings, detail(mediaStreams = listOf(video)), null, 0, null, null)
        assertEquals("AV1 · 2160p", content.rows.first { it.label == "VIDEO" }.value)
    }

    @Test
    fun `no video stream at all omits the VIDEO row entirely`() {
        val audio = stream(MediaStreamKind.AUDIO, codec = "aac")
        val content = StatsSheetFormat.build(strings, detail(mediaStreams = listOf(audio)), null, 0, null, null)
        assertTrue(content.rows.none { it.label == "VIDEO" })
    }

    @Test
    fun `no audio stream at all omits the AUDIO row entirely`() {
        val video = stream(MediaStreamKind.VIDEO, codec = "hevc")
        val content = StatsSheetFormat.build(strings, detail(mediaStreams = listOf(video)), null, 0, null, null)
        assertTrue(content.rows.none { it.label == "AUDIO" })
    }

    @Test
    fun `the default audio stream is preferred over the first stream when both exist`() {
        val nonDefault = stream(MediaStreamKind.AUDIO, codec = "ac3", isDefault = false)
        val default = stream(MediaStreamKind.AUDIO, codec = "truehd", isDefault = true)
        val content = StatsSheetFormat.build(strings, detail(mediaStreams = listOf(nonDefault, default)), null, 0, null, null)
        assertTrue(content.rows.first { it.label == "AUDIO" }.value.startsWith("TRUEHD"))
    }

    @Test
    fun `fps formatting trims trailing zeros including a whole-number rate`() {
        val whole = stream(MediaStreamKind.VIDEO, codec = "h264", avgFrameRate = 24.0f)
        val fractional = stream(MediaStreamKind.VIDEO, codec = "h264", avgFrameRate = 29.97f)
        assertEquals(
            "H264 · 24fps",
            StatsSheetFormat.build(strings, detail(mediaStreams = listOf(whole)), null, 0, null, null).rows.first { it.label == "VIDEO" }.value,
        )
        assertEquals(
            "H264 · 29.97fps",
            StatsSheetFormat.build(strings, detail(mediaStreams = listOf(fractional)), null, 0, null, null).rows.first { it.label == "VIDEO" }.value,
        )
    }

    @Test
    fun `kHz formatting shows one decimal only when non-integral`() {
        val integral = stream(MediaStreamKind.AUDIO, codec = "aac", sampleRate = 48_000)
        val fractional = stream(MediaStreamKind.AUDIO, codec = "flac", sampleRate = 44_100)
        assertEquals(
            "AAC · 48kHz",
            StatsSheetFormat.build(strings, detail(mediaStreams = listOf(integral)), null, 0, null, null).rows.first { it.label == "AUDIO" }.value,
        )
        assertEquals(
            "FLAC · 44.1kHz",
            StatsSheetFormat.build(strings, detail(mediaStreams = listOf(fractional)), null, 0, null, null).rows.first { it.label == "AUDIO" }.value,
        )
    }

    @Test
    fun `container row drops the size when absent and drops entirely when both are absent`() {
        val withExtOnly = detail(container = "mp4")
        assertEquals(
            "MP4",
            StatsSheetFormat.build(strings, withExtOnly, null, 0, null, null).rows.first { it.label == "CONTAINER" }.value,
        )
        val withNeither = detail()
        assertTrue(StatsSheetFormat.build(strings, withNeither, null, 0, null, null).rows.none { it.label == "CONTAINER" })
    }

    @Test
    fun `SOURCE row is omitted when serverName is null`() {
        val content = StatsSheetFormat.build(strings, detail(), null, 0, serverName = null, live = null)
        assertTrue(content.rows.none { it.label == "SOURCE" })
    }

    @Test
    fun `live rows are omitted while live is null and preserve every available metric`() {
        val staticRows = StatsSheetFormat.build(strings, detail(), null, 0, null, live = null).rows
        assertTrue(staticRows.none { it.label in setOf("BUFFER", "NETWORK", "HEALTH") })

        val content = StatsSheetFormat.build(
            strings,
            detail(),
            null,
            0,
            null,
            live = liveStats(
                bufferedAheadMs = 7_250L,
                allocatedBufferBytes = 3L * 1024L * 1024L,
                bandwidthBytesPerSecond = 1_250_000L,
                state = PlaybackLiveState.BUFFERING,
                droppedFrames = 12L,
            ),
        )
        assertEquals("7.3s ahead · 3.0 of 64.0 MiB · heap 300.0", content.rows.first { it.label == "BUFFER" }.value)
        assertEquals("10.00 Mbit/s", content.rows.first { it.label == "NETWORK" }.value)
        assertEquals("Buffering · 12 dropped", content.rows.first { it.label == "HEALTH" }.value)
    }

    @Test
    fun `unknown network estimate remains visible as unavailable`() {
        val content = StatsSheetFormat.build(strings, detail(), null, 0, null, live = liveStats(0L, 0L))
        assertEquals("—", content.rows.first { it.label == "NETWORK" }.value)
    }

    @Test
    fun `label column grows to the widest label and keeps its minimum`() {
        assertEquals(120, StatsSheetFormat.labelColumnPx(listOf(60, 120, 90), minPx = 75))
        assertEquals(75, StatsSheetFormat.labelColumnPx(listOf(40, 70), minPx = 75))
        assertEquals(75, StatsSheetFormat.labelColumnPx(emptyList(), minPx = 75))
    }
}
