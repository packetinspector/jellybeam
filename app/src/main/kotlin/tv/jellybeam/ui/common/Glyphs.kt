package tv.jellybeam.ui.common

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import tv.jellybeam.player.drawPlayGlyph

/** A mark drawn into its box in [tint]: the one glyph form of every pill and transport button. */
internal typealias Glyph = DrawScope.(tint: Color) -> Unit

/** The player's own play mark, so music, QuickView and video read the same. */
internal val PlayGlyph: Glyph = { drawPlayGlyph(it) }

/** Queue: three list lines and a play mark. */
internal val QueueGlyph: Glyph = { tint ->
    val w = size.width
    val h = size.height
    val stroke = w * 0.09f
    drawLine(tint, Offset(w * 0.17f, h * 0.25f), Offset(w * 0.71f, h * 0.25f), stroke, StrokeCap.Round)
    drawLine(tint, Offset(w * 0.17f, h * 0.46f), Offset(w * 0.71f, h * 0.46f), stroke, StrokeCap.Round)
    drawLine(tint, Offset(w * 0.17f, h * 0.67f), Offset(w * 0.5f, h * 0.67f), stroke, StrokeCap.Round)
    val play = Path().apply {
        moveTo(w * 0.62f, h * 0.58f)
        lineTo(w * 0.88f, h * 0.73f)
        lineTo(w * 0.62f, h * 0.88f)
        close()
    }
    drawPath(play, tint)
}

/** A shuffle mark (two crossing arrows). */
internal val ShuffleGlyph: Glyph = { tint ->
    val w = size.width
    val h = size.height
    val stroke = Stroke(width = w * 0.11f, cap = StrokeCap.Round)
    val down = Path().apply {
        moveTo(w * 0.08f, h * 0.25f)
        cubicTo(w * 0.45f, h * 0.25f, w * 0.5f, h * 0.75f, w * 0.88f, h * 0.75f)
    }
    val up = Path().apply {
        moveTo(w * 0.08f, h * 0.75f)
        cubicTo(w * 0.45f, h * 0.75f, w * 0.5f, h * 0.25f, w * 0.88f, h * 0.25f)
    }
    drawPath(down, tint, style = stroke)
    drawPath(up, tint, style = stroke)
    drawLine(tint, Offset(w * 0.75f, h * 0.12f), Offset(w * 0.9f, h * 0.25f), w * 0.11f, StrokeCap.Round)
    drawLine(tint, Offset(w * 0.75f, h * 0.88f), Offset(w * 0.9f, h * 0.75f), w * 0.11f, StrokeCap.Round)
}

/** Replay: a loop open at the top-left, its arrowhead at the open end pointing back along the loop. */
internal val ReplayGlyph: Glyph = { tint ->
    val w = size.width
    val h = size.height
    val radius = w * 0.3f
    val centre = Offset(w * 0.5f, h * 0.56f)
    drawArc(
        color = tint,
        startAngle = -90f,
        sweepAngle = 290f,
        useCenter = false,
        topLeft = Offset(centre.x - radius, centre.y - radius),
        size = Size(radius * 2f, radius * 2f),
        style = Stroke(width = w * 0.1f, cap = StrokeCap.Butt),
    )
    val head = Path().apply {
        moveTo(centre.x - w * 0.2f, centre.y - radius)
        lineTo(centre.x, centre.y - radius - w * 0.16f)
        lineTo(centre.x, centre.y - radius + w * 0.16f)
        close()
    }
    drawPath(head, tint)
}

/** A right-pointing chevron: the "more" mark. */
internal val ChevronGlyph: Glyph = { tint ->
    val w = size.width
    val h = size.height
    val chevron = Path().apply {
        moveTo(w * 0.36f, h * 0.2f)
        lineTo(w * 0.66f, h * 0.5f)
        lineTo(w * 0.36f, h * 0.8f)
    }
    drawPath(chevron, tint, style = Stroke(width = w * 0.1f, cap = StrokeCap.Round, join = StrokeJoin.Round))
}

/** A line icon from SVG path data [d] on a 24-unit grid, stroked 2.2 units with round ends, never filled; parsed once, on first draw. */
internal fun strokePathGlyph(d: String): Glyph {
    val path by lazy(LazyThreadSafetyMode.NONE) { PathParser().parsePathString(d).toPath() }
    return { tint ->
        scale(size.width / 24f, size.height / 24f, pivot = Offset.Zero) {
            drawPath(path, tint, style = Stroke(width = 2.2f, cap = StrokeCap.Round, join = StrokeJoin.Round))
        }
    }
}

/** [glyph] at [size] in [tint]. */
@Composable
internal fun GlyphIcon(glyph: Glyph, tint: Color, size: Dp, modifier: Modifier = Modifier) {
    Canvas(modifier.size(size)) { glyph(tint) }
}
