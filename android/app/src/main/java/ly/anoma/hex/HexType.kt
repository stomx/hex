package ly.anoma.hex

import android.content.res.Configuration
import android.graphics.Typeface
import android.graphics.fonts.FontFamily as NativeFontFamily
import android.graphics.fonts.Font as NativeFont
import android.graphics.text.LineBreakConfig
import android.os.Build
import android.widget.TextView
import androidx.compose.material3.Typography
import androidx.compose.ui.text.ExperimentalTextApi
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineBreak

@OptIn(ExperimentalTextApi::class)
internal val inter = FontFamily(*listOf(400, 500, 600, 700).map { w ->
    Font(R.font.inter_variable, weight = FontWeight(w),
        variationSettings = FontVariation.Settings(FontVariation.weight(w)))
}.toTypedArray())

// Korean puts spaces between words but would otherwise wrap between syllables, as the default breaker allows;
// Phrase keeps a word whole. Android 13 and later; earlier releases ignore it. Only Korean gets it ([isKorean]):
// every other language wraps as it did before Korean.
internal val phraseBreaks = LineBreak(LineBreak.Strategy.Simple, LineBreak.Strictness.Normal, LineBreak.WordBreak.Phrase)

/** Whether the app's language is Korean, the one language that wraps at [phraseBreaks] and gets [scaledLines]. */
internal fun Configuration.isKorean() = locales[0].language == "ko"

private fun TextStyle.inInter() = copy(fontFamily = inter, fontFeatureSettings = "tnum")
internal val hexTypography = Typography().run {
    copy(
        displayLarge = displayLarge.inInter(),
        displayMedium = displayMedium.inInter(),
        displaySmall = displaySmall.inInter(),
        headlineLarge = headlineLarge.inInter(),
        headlineMedium = headlineMedium.inInter(),
        headlineSmall = headlineSmall.inInter(),
        titleLarge = titleLarge.inInter(),
        titleMedium = titleMedium.inInter(),
        titleSmall = titleSmall.inInter(),
        bodyLarge = bodyLarge.inInter(),
        bodyMedium = bodyMedium.inInter(),
        bodySmall = bodySmall.inInter(),
        labelLarge = labelLarge.inInter(),
        labelMedium = labelMedium.inInter(),
        labelSmall = labelSmall.inInter(),
    )
}

/** [hexTypography] for Korean: the same styles, wrapping at [phraseBreaks]. */
internal val hexTypographyKorean = hexTypography.run {
    copy(
        displayLarge = displayLarge.copy(lineBreak = phraseBreaks),
        displayMedium = displayMedium.copy(lineBreak = phraseBreaks),
        displaySmall = displaySmall.copy(lineBreak = phraseBreaks),
        headlineLarge = headlineLarge.copy(lineBreak = phraseBreaks),
        headlineMedium = headlineMedium.copy(lineBreak = phraseBreaks),
        headlineSmall = headlineSmall.copy(lineBreak = phraseBreaks),
        titleLarge = titleLarge.copy(lineBreak = phraseBreaks),
        titleMedium = titleMedium.copy(lineBreak = phraseBreaks),
        titleSmall = titleSmall.copy(lineBreak = phraseBreaks),
        bodyLarge = bodyLarge.copy(lineBreak = phraseBreaks),
        bodyMedium = bodyMedium.copy(lineBreak = phraseBreaks),
        bodySmall = bodySmall.copy(lineBreak = phraseBreaks),
        labelLarge = labelLarge.copy(lineBreak = phraseBreaks),
        labelMedium = labelMedium.copy(lineBreak = phraseBreaks),
        labelSmall = labelSmall.copy(lineBreak = phraseBreaks),
    )
}

// Android supplies missing script/emoji glyphs; all Hex-owned Latin labels use the same resource.
// One typeface per weight: fontVariationSettings on each label made a new native typeface every time the keys
// were drawn, and the keyboard's native memory grew with each field it opened in.
private val interWeights = HashMap<Int, Typeface>()
internal fun TextView.useInter(weight: Int) {
    typeface = interWeights.getOrPut(weight) {
        val font = NativeFont.Builder(resources, R.font.inter_variable).setWeight(weight)
            .setFontVariationSettings("'wght' $weight, 'opsz' 14").build()
        Typeface.CustomFallbackBuilder(NativeFontFamily.Builder(font).build()).setSystemFallback("sans-serif").build()
    }
    fontFeatureSettings = "tnum"
    // As hexTypographyKorean does for Compose text: Korean wraps at its spaces, and every other language wraps as before.
    // The text locale is the one the breaker follows, so the style goes only where it can take effect.
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && textLocale.language == "ko") {
        lineBreakWordStyle = LineBreakConfig.LINE_BREAK_WORD_STYLE_PHRASE
    }
}
