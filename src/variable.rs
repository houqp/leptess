// ⚠️ This file is generated
// ⚠️ Regenerate with `make src/variable.rs`

use std::ffi::CStr;

/// Enum representing different variable options accepted by Tesseract
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variable {
    /// Number of Class Pruner Levels
    ///
    /// Example value: `"3"`
    ClassifyNumCpLevels,
    /// Max pixel gap for broken pixed pitch
    ///
    /// Example value: `"3"`
    TextordDotmatrixGap,
    /// Block to do debug on
    ///
    /// Example value: `"0"`
    TextordDebugBlock,
    /// Max range test on pitch
    ///
    /// Example value: `"2"`
    TextordPitchRange,
    /// Rows required to outvote a veto
    ///
    /// Example value: `"5"`
    TextordWordsVetoPower,
    /// Show stroke widths
    ///
    /// Example value: `"0"`
    TextordTabfindShowStrokewidths,
    /// Use new fast algorithm
    ///
    /// Example value: `"6"`
    PitsyncLinearVersion,
    /// Max advance fake generation
    ///
    /// Example value: `"1"`
    PitsyncFakeDepth,
    /// Max lost before fallback line used
    ///
    /// Example value: `"10"`
    OldblHoledLosscount,
    /// For smooth factor
    ///
    /// Example value: `"4"`
    TextordSkewsmoothOffset,
    /// For smooth factor
    ///
    /// Example value: `"1"`
    TextordSkewsmoothOffset2,
    /// coord of test pt
    ///
    /// Example value: `"-2147483647"`
    TextordTestX,
    /// coord of test pt
    ///
    /// Example value: `"-2147483647"`
    TextordTestY,
    /// Min blobs before gradient counted
    ///
    /// Example value: `"4"`
    TextordMinBlobsInRow,
    /// Min blobs in each spline segment
    ///
    /// Example value: `"8"`
    TextordSplineMinblobs,
    /// Size of window for spline segmentation
    ///
    /// Example value: `"6"`
    TextordSplineMedianwin,
    /// Max number of blobs a big blob can overlap
    ///
    /// Example value: `"4"`
    TextordMaxBlobOverlaps,
    /// Min credible pixel xheight
    ///
    /// Example value: `"10"`
    TextordMinXheight,
    /// Number of linew fits to do
    ///
    /// Example value: `"12"`
    TextordLmsLineTrials,
    /// Show image blobs
    ///
    /// Example value: `"0"`
    TextordTabfindShowImages,
    /// Max allowed bending of chop cells
    ///
    /// Example value: `"2"`
    TextordFpChopError,
    /// Max number of children inside a character outline
    ///
    /// Example value: `"10"`
    EdgesMaxChildrenPerOutline,
    /// Max layers of nested children inside a character outline
    ///
    /// Example value: `"5"`
    EdgesMaxChildrenLayers,
    /// Importance ratio for chucking outlines
    ///
    /// Example value: `"10"`
    EdgesChildrenPerGrandchild,
    /// Max holes allowed in blob
    ///
    /// Example value: `"45"`
    EdgesChildrenCountLimit,
    /// Min pixels for potential char in box
    ///
    /// Example value: `"12"`
    EdgesMinNonhole,
    /// Max lensq/area for acceptable child outline
    ///
    /// Example value: `"40"`
    EdgesPathareaRatio,
    /// Debug level for split shiro\-rekha process\.
    ///
    /// Example value: `"0"`
    DevanagariSplitDebuglevel,
    /// Show partition bounds, waiting if >1
    ///
    /// Example value: `"0"`
    TextordTabfindShowPartitions,
    /// Debug tab finding
    ///
    /// Example value: `"0"`
    TextordDebugTabfind,
    /// Turn on output related to bugs in tab finding
    ///
    /// Example value: `"0"`
    TextordDebugBugs,
    /// Left edge of debug reporting rectangle
    ///
    /// Example value: `"-1"`
    TextordTestregionLeft,
    /// Top edge of debug reporting rectangle
    ///
    /// Example value: `"-1"`
    TextordTestregionTop,
    /// Right edge of debug rectangle
    ///
    /// Example value: `"2147483647"`
    TextordTestregionRight,
    /// Bottom edge of debug rectangle
    ///
    /// Example value: `"2147483647"`
    TextordTestregionBottom,
    /// Editor image X Pos
    ///
    /// Example value: `"590"`
    EditorImageXpos,
    /// Editor image Y Pos
    ///
    /// Example value: `"10"`
    EditorImageYpos,
    /// Add to image height for menu bar
    ///
    /// Example value: `"50"`
    EditorImageMenuheight,
    /// Word bounding box colour
    ///
    /// Example value: `"7"`
    EditorImageWordBbColor,
    /// Blob bounding box colour
    ///
    /// Example value: `"4"`
    EditorImageBlobBbColor,
    /// Correct text colour
    ///
    /// Example value: `"2"`
    EditorImageTextColor,
    /// Editor debug window X Pos
    ///
    /// Example value: `"50"`
    EditorDbwinXpos,
    /// Editor debug window Y Pos
    ///
    /// Example value: `"500"`
    EditorDbwinYpos,
    /// Editor debug window height
    ///
    /// Example value: `"24"`
    EditorDbwinHeight,
    /// Editor debug window width
    ///
    /// Example value: `"80"`
    EditorDbwinWidth,
    /// Word window X Pos
    ///
    /// Example value: `"60"`
    EditorWordXpos,
    /// Word window Y Pos
    ///
    /// Example value: `"510"`
    EditorWordYpos,
    /// Word window height
    ///
    /// Example value: `"240"`
    EditorWordHeight,
    /// Word window width
    ///
    /// Example value: `"655"`
    EditorWordWidth,
    /// Display splits
    ///
    /// Example value: `"0"`
    WordrecDisplaySplits,
    /// Debug old poly
    ///
    /// Example value: `"0"`
    PolyDebug,
    /// More accurate approx on wide things
    ///
    /// Example value: `"1"`
    PolyWideObjectsBetter,
    /// Display Blobs
    ///
    /// Example value: `"0"`
    WordrecDisplayAllBlobs,
    /// Blob pause
    ///
    /// Example value: `"0"`
    WordrecBlobPause,
    /// Do fixed pitch chopping
    ///
    /// Example value: `"1"`
    TextordFpChopping,
    /// Force proportional word segmentation on all rows
    ///
    /// Example value: `"0"`
    TextordForceMakePropWords,
    /// Chopper is being tested\.
    ///
    /// Example value: `"0"`
    TextordChopperTest,
    /// Chop underlines & put back
    ///
    /// Example value: `"1"`
    TextordRestoreUnderlines,
    /// Display separate words
    ///
    /// Example value: `"0"`
    TextordShowInitialWords,
    /// Display separate words
    ///
    /// Example value: `"0"`
    TextordShowNewWords,
    /// Display forced fixed pitch words
    ///
    /// Example value: `"0"`
    TextordShowFixedWords,
    /// Moan about prop blocks
    ///
    /// Example value: `"0"`
    TextordBlocksallFixed,
    /// Moan about fixed pitch blocks
    ///
    /// Example value: `"0"`
    TextordBlocksallProp,
    /// Dump stats when moaning
    ///
    /// Example value: `"0"`
    TextordBlocksallTesting,
    /// Do current test
    ///
    /// Example value: `"0"`
    TextordTestMode,
    /// Scale scores on big words
    ///
    /// Example value: `"0"`
    TextordPitchScalebigwords,
    /// All doc is proportial text
    ///
    /// Example value: `"0"`
    TextordAllProp,
    /// Debug on fixed pitch test
    ///
    /// Example value: `"0"`
    TextordDebugPitchTest,
    /// Turn off dp fixed pitch algorithm
    ///
    /// Example value: `"0"`
    TextordDisablePitchTest,
    /// Do even faster pitch algorithm
    ///
    /// Example value: `"0"`
    TextordFastPitchTest,
    /// Write full metric stuff
    ///
    /// Example value: `"0"`
    TextordDebugPitchMetric,
    /// Draw row\-level cuts
    ///
    /// Example value: `"0"`
    TextordShowRowCuts,
    /// Draw page\-level cuts
    ///
    /// Example value: `"0"`
    TextordShowPageCuts,
    /// Use correct answer for fixed/prop
    ///
    /// Example value: `"0"`
    TextordPitchCheat,
    /// Attempt whole doc/block fixed pitch
    ///
    /// Example value: `"0"`
    TextordBlockndocFixed,
    /// Show table regions
    ///
    /// Example value: `"0"`
    TextordShowTables,
    /// Debug table marking steps in detail
    ///
    /// Example value: `"0"`
    TextordTablefindShowMark,
    /// Show page stats used in table finding
    ///
    /// Example value: `"0"`
    TextordTablefindShowStats,
    /// Enables the table recognizer for table layout and filtering\.
    ///
    /// Example value: `"0"`
    TextordTablefindRecognizeTables,
    /// Show tab candidates
    ///
    /// Example value: `"0"`
    TextordTabfindShowInitialtabs,
    /// Show tab vectors
    ///
    /// Example value: `"0"`
    TextordTabfindShowFinaltabs,
    /// Only run stroke widths
    ///
    /// Example value: `"0"`
    TextordTabfindOnlyStrokewidths,
    /// Use original wiseowl xheight
    ///
    /// Example value: `"0"`
    TextordReallyOldXheight,
    /// Debug old baseline generation
    ///
    /// Example value: `"0"`
    TextordOldblDebug,
    /// Debug baseline generation
    ///
    /// Example value: `"0"`
    TextordDebugBaselines,
    /// Use para default mechanism
    ///
    /// Example value: `"1"`
    TextordOldblParadef,
    /// Split stepped splines
    ///
    /// Example value: `"1"`
    TextordOldblSplitSplines,
    /// Merge suspect partitions
    ///
    /// Example value: `"1"`
    TextordOldblMergeParts,
    /// Improve correlation of heights
    ///
    /// Example value: `"1"`
    OldblCorrfix,
    /// Fix bug in modes threshold for xheights
    ///
    /// Example value: `"0"`
    OldblXhfix,
    /// Make baselines for ocropus
    ///
    /// Example value: `"0"`
    TextordOcropusMode,
    /// Vigorously remove noise
    ///
    /// Example value: `"0"`
    TextordHeavyNr,
    /// Display row accumulation
    ///
    /// Example value: `"0"`
    TextordShowInitialRows,
    /// Display page correlated rows
    ///
    /// Example value: `"0"`
    TextordShowParallelRows,
    /// Display rows after expanding
    ///
    /// Example value: `"0"`
    TextordShowExpandedRows,
    /// Display rows after final fitting
    ///
    /// Example value: `"0"`
    TextordShowFinalRows,
    /// Display blob bounds after pre\-ass
    ///
    /// Example value: `"0"`
    TextordShowFinalBlobs,
    /// Tests refer to land/port
    ///
    /// Example value: `"0"`
    TextordTestLandscape,
    /// Force parallel baselines
    ///
    /// Example value: `"1"`
    TextordParallelBaselines,
    /// Force straight baselines
    ///
    /// Example value: `"0"`
    TextordStraightBaselines,
    /// Use old baseline algorithm
    ///
    /// Example value: `"1"`
    TextordOldBaselines,
    /// Use old xheight algorithm
    ///
    /// Example value: `"0"`
    TextordOldXheight,
    /// Use spline baseline
    ///
    /// Example value: `"1"`
    TextordFixXheightBug,
    /// Prevent multiple baselines
    ///
    /// Example value: `"1"`
    TextordFixMakerowBug,
    /// Test xheight algorithms
    ///
    /// Example value: `"0"`
    TextordDebugXheights,
    /// Bias skew estimates with line length
    ///
    /// Example value: `"1"`
    TextordBiasedSkewcalc,
    /// Interpolate across gaps
    ///
    /// Example value: `"1"`
    TextordInterpolatingSkew,
    /// Use test xheight mechanism
    ///
    /// Example value: `"1"`
    TextordNewInitialXheight,
    /// Print test blob information
    ///
    /// Example value: `"0"`
    TextordDebugBlob,
    /// Say which blocks have tables
    ///
    /// Example value: `"0"`
    GapmapDebug,
    /// Use large space at start and end of rows
    ///
    /// Example value: `"0"`
    GapmapUseEnds,
    /// Ensure gaps not less than 2quanta wide
    ///
    /// Example value: `"0"`
    GapmapNoIsolatedQuanta,
    /// Use the new outline complexity module
    ///
    /// Example value: `"0"`
    EdgesUseNewOutlineComplexity,
    /// turn on debugging for this module
    ///
    /// Example value: `"0"`
    EdgesDebug,
    /// Remove boxy parents of char\-like children
    ///
    /// Example value: `"0"`
    EdgesChildrenFix,
    /// Draw fixed pitch cell boundaries
    ///
    /// Example value: `"0"`
    TextordShowFixedCuts,
    /// Whether to create a debug image for split shiro\-rekha process\.
    ///
    /// Example value: `"0"`
    DevanagariSplitDebugimage,
    /// Show partition bounds
    ///
    /// Example value: `"0"`
    TextordTabfindShowInitialPartitions,
    /// Show blobs rejected as noise
    ///
    /// Example value: `"0"`
    TextordTabfindShowRejectBlobs,
    /// Show column bounds
    ///
    /// Example value: `"0"`
    TextordTabfindShowColumns,
    /// Show final block bounds
    ///
    /// Example value: `"0"`
    TextordTabfindShowBlocks,
    /// run table detection
    ///
    /// Example value: `"1"`
    TextordTabfindFindTables,
    /// If true, word delimiter spaces are assumed to have variable width, even though characters have fixed pitch\.
    ///
    /// Example value: `"0"`
    TextordSpaceSizeIsVariable,
    /// Make debug windows printable
    ///
    /// Example value: `"0"`
    TextordDebugPrintable,
    /// Save input bi image
    ///
    /// Example value: `"0"`
    EquationdetectSaveBiImage,
    /// Save special character image
    ///
    /// Example value: `"0"`
    EquationdetectSaveSptImage,
    /// Save the seed image
    ///
    /// Example value: `"0"`
    EquationdetectSaveSeedImage,
    /// Save the merged image
    ///
    /// Example value: `"0"`
    EquationdetectSaveMergedImage,
    /// Stream a filelist from stdin
    ///
    /// Example value: `"0"`
    StreamFilelist,
    /// File to send tprintf output to
    DebugFile,
    /// Function used for calculation of dot product
    ///
    /// Example value: `"generic"`
    Dotproduct,
    /// Default font name to be used in training
    ///
    /// Example value: `"UnknownFont"`
    ClassifyFontName,
    /// Name of debugfile
    ///
    /// Example value: `"FXDebug"`
    FxDebugfile,
    /// Editor image window name
    ///
    /// Example value: `"EditorImage"`
    EditorImageWinName,
    /// Editor debug window name
    ///
    /// Example value: `"EditorDBWin"`
    EditorDbwinName,
    /// BL normalized word window
    ///
    /// Example value: `"BlnWords"`
    EditorWordName,
    /// Title of output document \(used for hOCR and PDF output\)
    DocumentTitle,
    /// Pico Feature Length
    ///
    /// Example value: `"0.05"`
    ClassifyPicoFeatureLength,
    /// Norm adjust midpoint \.\.\.
    ///
    /// Example value: `"32"`
    ClassifyNormAdjMidpoint,
    /// Norm adjust curl \.\.\.
    ///
    /// Example value: `"2"`
    ClassifyNormAdjCurl,
    /// Slope below which lines are called horizontal
    ///
    /// Example value: `"0.414214"`
    ClassifyMinSlope,
    /// Slope above which lines are called vertical
    ///
    /// Example value: `"2.41421"`
    ClassifyMaxSlope,
    /// Class Pruner Angle Pad Loose
    ///
    /// Example value: `"45"`
    ClassifyCpAnglePadLoose,
    /// Class Pruner Angle Pad Medium
    ///
    /// Example value: `"20"`
    ClassifyCpAnglePadMedium,
    /// CLass Pruner Angle Pad Tight
    ///
    /// Example value: `"10"`
    ClassifyCpAnglePadTight,
    /// Class Pruner End Pad Loose
    ///
    /// Example value: `"0.5"`
    ClassifyCpEndPadLoose,
    /// Class Pruner End Pad Medium
    ///
    /// Example value: `"0.5"`
    ClassifyCpEndPadMedium,
    /// Class Pruner End Pad Tight
    ///
    /// Example value: `"0.5"`
    ClassifyCpEndPadTight,
    /// Class Pruner Side Pad Loose
    ///
    /// Example value: `"2.5"`
    ClassifyCpSidePadLoose,
    /// Class Pruner Side Pad Medium
    ///
    /// Example value: `"1.2"`
    ClassifyCpSidePadMedium,
    /// Class Pruner Side Pad Tight
    ///
    /// Example value: `"0.6"`
    ClassifyCpSidePadTight,
    /// Proto Pruner Angle Pad
    ///
    /// Example value: `"45"`
    ClassifyPpAnglePad,
    /// Proto Prune End Pad
    ///
    /// Example value: `"0.5"`
    ClassifyPpEndPad,
    /// Proto Pruner Side Pad
    ///
    /// Example value: `"2.5"`
    ClassifyPpSidePad,
    /// Fraction of x to ignore
    ///
    /// Example value: `"0.1"`
    TextordUnderlineOffset,
    /// Smoothing gap stats
    ///
    /// Example value: `"0.05"`
    TextordWordstatsSmoothFactor,
    /// Smoothing width stats
    ///
    /// Example value: `"0.1"`
    TextordWidthSmoothFactor,
    /// Ile of blob widths for space est
    ///
    /// Example value: `"0.4"`
    TextordWordsWidthIle,
    /// Multiple of xheight
    ///
    /// Example value: `"4"`
    TextordWordsMaxspace,
    /// Max believable third space
    ///
    /// Example value: `"3.5"`
    TextordWordsDefaultMaxspace,
    /// Fraction of xheight
    ///
    /// Example value: `"0.6"`
    TextordWordsDefaultMinspace,
    /// Fraction of xheight
    ///
    /// Example value: `"0.3"`
    TextordWordsMinMinspace,
    /// Fraction of xheight
    ///
    /// Example value: `"0.2"`
    TextordWordsDefaultNonspace,
    /// Max initial cluster size
    ///
    /// Example value: `"0.25"`
    TextordWordsInitialLower,
    /// Min initial cluster spacing
    ///
    /// Example value: `"0.15"`
    TextordWordsInitialUpper,
    /// Fraction of valid gaps needed
    ///
    /// Example value: `"0.75"`
    TextordWordsMinlarge,
    /// Pitch sync threshold
    ///
    /// Example value: `"0.04"`
    TextordWordsPitchsdThreshold,
    /// Threshold for definite fixed
    ///
    /// Example value: `"0.016"`
    TextordWordsDefFixed,
    /// Threshold for definite prop
    ///
    /// Example value: `"0.09"`
    TextordWordsDefProp,
    /// Fraction of xheight for sameness
    ///
    /// Example value: `"0.08"`
    TextordPitchRowsimilarity,
    /// Max initial cluster size
    ///
    /// Example value: `"0.5"`
    WordsInitialLower,
    /// Min initial cluster spacing
    ///
    /// Example value: `"0.15"`
    WordsInitialUpper,
    /// Fraction of xheight
    ///
    /// Example value: `"0.25"`
    WordsDefaultPropNonspace,
    /// Fraction of xheight
    ///
    /// Example value: `"0.75"`
    WordsDefaultFixedSpace,
    /// Allowed size variance
    ///
    /// Example value: `"0.6"`
    WordsDefaultFixedLimit,
    /// Non\-fuzzy spacing region
    ///
    /// Example value: `"0.3"`
    TextordWordsDefiniteSpread,
    /// Min ratio space/nonspace
    ///
    /// Example value: `"2.8"`
    TextordSpacesizeRatiofp,
    /// Min ratio space/nonspace
    ///
    /// Example value: `"2"`
    TextordSpacesizeRatioprop,
    /// Pitch IQR/Gap IQR threshold
    ///
    /// Example value: `"1.5"`
    TextordFpiqrRatio,
    /// Xh fraction noise in pitch
    ///
    /// Example value: `"0.2"`
    TextordMaxPitchIqr,
    /// Min width of decent blobs
    ///
    /// Example value: `"0.5"`
    TextordFpMinWidth,
    /// Ding rate for mid\-cuts
    ///
    /// Example value: `"0.2"`
    TextordProjectionScale,
    /// Ding rate for unbalanced char cells
    ///
    /// Example value: `"1"`
    TextordBalanceFactor,
    /// max fraction of mean blob width allowed for vertical gaps in vertical text
    ///
    /// Example value: `"0.5"`
    TextordTabvectorVerticalGapFraction,
    /// Fraction of box matches required to declare a line vertical
    ///
    /// Example value: `"0.5"`
    TextordTabvectorVerticalBoxRatio,
    /// Dist inside big blob for chopping
    ///
    /// Example value: `"0.75"`
    PitsyncJoinedEdge,
    /// Fraction of cut for free cuts
    ///
    /// Example value: `"0.25"`
    PitsyncOffsetFreecutFraction,
    /// Fraction of est allowed in calc
    ///
    /// Example value: `"0.4"`
    OldblXhfract,
    /// Max aspect ratio of a dot
    ///
    /// Example value: `"1.26"`
    OldblDotErrorSize,
    /// X fraction for new partition
    ///
    /// Example value: `"0.15"`
    TextordOldblJumplimit,
    /// Fraction of line spacing for quad
    ///
    /// Example value: `"0.02"`
    TextordSplineShiftFraction,
    /// Fraction of line spacing for outlier
    ///
    /// Example value: `"0.1"`
    TextordSplineOutlierFraction,
    /// Ile of gradients for page skew
    ///
    /// Example value: `"0.5"`
    TextordSkewIle,
    /// Lag for skew on row accumulation
    ///
    /// Example value: `"0.02"`
    TextordSkewLag,
    /// Max iqr/median for linespace
    ///
    /// Example value: `"0.2"`
    TextordLinespaceIqrlimit,
    /// Max width of blobs to make rows
    ///
    /// Example value: `"8"`
    TextordWidthLimit,
    /// Max width before chopping
    ///
    /// Example value: `"1.5"`
    TextordChopWidth,
    /// Factor to expand rows by in expand\_rows
    ///
    /// Example value: `"1"`
    TextordExpansionFactor,
    /// Fraction of linespace for good overlap
    ///
    /// Example value: `"0.375"`
    TextordOverlapX,
    /// fraction of linesize for min xheight
    ///
    /// Example value: `"0.25"`
    TextordMinxh,
    /// \* blob height for initial linesize
    ///
    /// Example value: `"1.25"`
    TextordMinLinesize,
    /// New row made if blob makes row this big
    ///
    /// Example value: `"1.3"`
    TextordExcessBlobsize,
    /// Fraction of neighbourhood
    ///
    /// Example value: `"0.4"`
    TextordOccupancyThreshold,
    /// Multiple of line\_size for underline
    ///
    /// Example value: `"2"`
    TextordUnderlineWidth,
    /// Min blob height/top to include blob top into xheight stats
    ///
    /// Example value: `"0.75"`
    TextordMinBlobHeightFraction,
    /// Min pile height to make xheight
    ///
    /// Example value: `"0.4"`
    TextordXheightModeFraction,
    /// Min pile height to make ascheight
    ///
    /// Example value: `"0.08"`
    TextordAscheightModeFraction,
    /// Min pile height to make descheight
    ///
    /// Example value: `"0.08"`
    TextordDescheightModeFraction,
    /// Min cap/xheight
    ///
    /// Example value: `"1.25"`
    TextordAscxRatioMin,
    /// Max cap/xheight
    ///
    /// Example value: `"1.8"`
    TextordAscxRatioMax,
    /// Min desc/xheight
    ///
    /// Example value: `"0.25"`
    TextordDescxRatioMin,
    /// Max desc/xheight
    ///
    /// Example value: `"0.6"`
    TextordDescxRatioMax,
    /// Accepted variation
    ///
    /// Example value: `"0.1"`
    TextordXheightErrorMargin,
    /// xht multiplier
    ///
    /// Example value: `"1.75"`
    GapmapBigGaps,
    /// Max distance of chop pt from vertex
    ///
    /// Example value: `"0.5"`
    TextordFpChopSnap,
    /// Min area fraction of child outline
    ///
    /// Example value: `"0.5"`
    EdgesChildarea,
    /// Min area fraction of grandchild for box
    ///
    /// Example value: `"0.875"`
    EdgesBoxarea,
    /// Fraction of width occupied
    ///
    /// Example value: `"0.5"`
    TextordUnderlineThreshold,
    /// Debug level for unichar ambiguities
    ///
    /// Example value: `"0"`
    AmbigsDebugLevel,
    /// Classify debug level
    ///
    /// Example value: `"0"`
    ClassifyDebugLevel,
    /// Normalization Method   \.\.\.
    ///
    /// Example value: `"1"`
    ClassifyNormMethod,
    /// Matcher Debug Level
    ///
    /// Example value: `"0"`
    MatcherDebugLevel,
    /// Matcher Debug Flags
    ///
    /// Example value: `"0"`
    MatcherDebugFlags,
    /// Learning Debug Level:
    ///
    /// Example value: `"0"`
    ClassifyLearningDebugLevel,
    /// Min \# of permanent classes
    ///
    /// Example value: `"1"`
    MatcherPermanentClassesMin,
    /// Reliable Config Threshold
    ///
    /// Example value: `"3"`
    MatcherMinExamplesForPrototyping,
    /// Enable adaption even if the ambiguities have not been seen
    ///
    /// Example value: `"5"`
    MatcherSufficientExamplesForPrototyping,
    /// Threshold for good protos during adaptive 0\-255
    ///
    /// Example value: `"230"`
    ClassifyAdaptProtoThreshold,
    /// Threshold for good features during adaptive 0\-255
    ///
    /// Example value: `"230"`
    ClassifyAdaptFeatureThreshold,
    /// Class Pruner Threshold 0\-255
    ///
    /// Example value: `"229"`
    ClassifyClassPrunerThreshold,
    /// Class Pruner Multiplier 0\-255:       
    ///
    /// Example value: `"15"`
    ClassifyClassPrunerMultiplier,
    /// Class Pruner CutoffStrength:         
    ///
    /// Example value: `"7"`
    ClassifyCpCutoffStrength,
    /// Integer Matcher Multiplier  0\-255:   
    ///
    /// Example value: `"10"`
    ClassifyIntegerMatcherMultiplier,
    /// Set to 1 for general debug info, to 2 for more details, to 3 to see all the debug messages
    ///
    /// Example value: `"0"`
    DawgDebugLevel,
    /// Debug level for hyphenated words\.
    ///
    /// Example value: `"0"`
    HyphenDebugLevel,
    /// Size of dict word to be treated as non\-dict word
    ///
    /// Example value: `"2"`
    StopperSmallwordSize,
    /// Stopper debug level
    ///
    /// Example value: `"0"`
    StopperDebugLevel,
    /// Max words to keep in list
    ///
    /// Example value: `"10"`
    TesseditTruncateWordchoiceLog,
    /// Maximum number of different character choices to consider during permutation\. This limit is especially useful when user patterns are specified, since overly generic patterns can result in dawg search exploring an overly large number of options\.
    ///
    /// Example value: `"10000"`
    MaxPermuterAttempts,
    /// Fix blobs that aren't chopped
    ///
    /// Example value: `"1"`
    RepairUnchoppedBlobs,
    /// Chop debug
    ///
    /// Example value: `"0"`
    ChopDebug,
    /// Split Length
    ///
    /// Example value: `"10000"`
    ChopSplitLength,
    /// Same distance
    ///
    /// Example value: `"2"`
    ChopSameDistance,
    /// Min Number of Points on Outline
    ///
    /// Example value: `"6"`
    ChopMinOutlinePoints,
    /// Max number of seams in seam\_pile
    ///
    /// Example value: `"150"`
    ChopSeamPileSize,
    /// Min Inside Angle Bend
    ///
    /// Example value: `"-50"`
    ChopInsideAngle,
    /// Min Outline Area
    ///
    /// Example value: `"2000"`
    ChopMinOutlineArea,
    /// Width of \(smaller\) chopped blobs above which we don't care that a chop is not near the center\.
    ///
    /// Example value: `"90"`
    ChopCenteredMaxwidth,
    /// X / Y  length weight
    ///
    /// Example value: `"3"`
    ChopXyWeight,
    /// Debug level for wordrec
    ///
    /// Example value: `"0"`
    WordrecDebugLevel,
    /// Max number of broken pieces to associate
    ///
    /// Example value: `"4"`
    WordrecMaxJoinChunks,
    /// SegSearch debug level
    ///
    /// Example value: `"0"`
    SegsearchDebugLevel,
    /// Maximum number of pain points stored in the queue
    ///
    /// Example value: `"2000"`
    SegsearchMaxPainPoints,
    /// Maximum number of pain point classifications per chunk that did not result in finding a better word choice\.
    ///
    /// Example value: `"20"`
    SegsearchMaxFutileClassifications,
    /// Language model debug level
    ///
    /// Example value: `"0"`
    LanguageModelDebugLevel,
    /// Maximum order of the character ngram model
    ///
    /// Example value: `"8"`
    LanguageModelNgramOrder,
    /// Maximum number of prunable \(those for which PrunablePath\(\) is true\) entries in each viterbi list recorded in BLOB\_CHOICEs
    ///
    /// Example value: `"10"`
    LanguageModelViterbiListMaxNumPrunable,
    /// Maximum size of viterbi lists recorded in BLOB\_CHOICEs
    ///
    /// Example value: `"500"`
    LanguageModelViterbiListMaxSize,
    /// Minimum length of compound words
    ///
    /// Example value: `"3"`
    LanguageModelMinCompoundLength,
    /// Display Segmentations
    ///
    /// Example value: `"0"`
    WordrecDisplaySegmentations,
    /// Page seg mode: 0=osd only, 1=auto\+osd, 2=auto\_only, 3=auto, 4=column, 5=block\_vert, 6=block, 7=line, 8=word, 9=word\_circle, 10=char,11=sparse\_text, 12=sparse\_text\+osd, 13=raw\_line \(Values from PageSegMode enum in publictypes\.h\)
    ///
    /// Example value: `"6"`
    TesseditPagesegMode,
    /// Which OCR engine\(s\) to run \(Tesseract, LSTM, both\)\. Defaults to loading and running the most accurate available\.
    ///
    /// Example value: `"1"`
    TesseditOcrEngineMode,
    /// Whether to use the top\-line splitting process for Devanagari documents while performing page\-segmentation\.
    ///
    /// Example value: `"0"`
    PagesegDevanagariSplitStrategy,
    /// Whether to use the top\-line splitting process for Devanagari documents while performing ocr\.
    ///
    /// Example value: `"0"`
    OcrDevanagariSplitStrategy,
    /// Debug level for BiDi
    ///
    /// Example value: `"0"`
    BidiDebug,
    /// Debug level
    ///
    /// Example value: `"1"`
    ApplyboxDebug,
    /// Page number to apply boxes from
    ///
    /// Example value: `"0"`
    ApplyboxPage,
    /// Amount of debug output for bigram correction\.
    ///
    /// Example value: `"0"`
    TesseditBigramDebug,
    /// Debug reassignment of small outlines
    ///
    /// Example value: `"0"`
    DebugNoiseRemoval,
    /// Max diacritics to apply to a blob
    ///
    /// Example value: `"8"`
    NoiseMaxperblob,
    /// Max diacritics to apply to a word
    ///
    /// Example value: `"16"`
    NoiseMaxperword,
    /// Reestimate debug
    ///
    /// Example value: `"0"`
    DebugXHtLevel,
    /// alphas in a good word
    ///
    /// Example value: `"2"`
    QualityMinInitialAlphasReqd,
    /// Adaptation decision algorithm for tess
    ///
    /// Example value: `"39"`
    TesseditTessAdaptionMode,
    /// Print multilang debug info\.
    ///
    /// Example value: `"0"`
    MultilangDebugLevel,
    /// Print paragraph debug info\.
    ///
    /// Example value: `"0"`
    ParagraphDebugLevel,
    /// Only preserve wds longer than this
    ///
    /// Example value: `"2"`
    TesseditPreserveMinWdLen,
    /// For adj length in rating per ch
    ///
    /// Example value: `"10"`
    CrunchRatingMax,
    /// How many potential indicators needed
    ///
    /// Example value: `"1"`
    CrunchPotIndicators,
    /// Don't crunch words with long lower case strings
    ///
    /// Example value: `"4"`
    CrunchLeaveLcStrings,
    /// Don't crunch words with long lower case strings
    ///
    /// Example value: `"4"`
    CrunchLeaveUcStrings,
    /// Crunch words with long repetitions
    ///
    /// Example value: `"3"`
    CrunchLongRepetitions,
    /// As it says
    ///
    /// Example value: `"0"`
    CrunchDebug,
    /// How many non\-noise blbs either side?
    ///
    /// Example value: `"1"`
    FixspNonNoiseLimit,
    /// What constitues done for spacing
    ///
    /// Example value: `"1"`
    FixspDoneMode,
    /// Contextual fixspace debug
    ///
    /// Example value: `"0"`
    DebugFixSpaceLevel,
    /// Max allowed deviation of blob top outside of font data
    ///
    /// Example value: `"8"`
    XHtAcceptanceTolerance,
    /// Min change in xht before actually trying it
    ///
    /// Example value: `"8"`
    XHtMinChange,
    /// Debug level for sub & superscript fixer
    ///
    /// Example value: `"0"`
    SuperscriptDebug,
    /// Set JPEG quality level
    ///
    /// Example value: `"85"`
    JpgQuality,
    /// Specify DPI for input image
    ///
    /// Example value: `"0"`
    UserDefinedDpi,
    /// Specify minimum characters to try during OSD
    ///
    /// Example value: `"50"`
    MinCharactersToTry,
    /// Suspect marker level
    ///
    /// Example value: `"99"`
    SuspectLevel,
    /// Don't suspect dict wds longer than this
    ///
    /// Example value: `"2"`
    SuspectShortWords,
    /// Rejection algorithm
    ///
    /// Example value: `"0"`
    TesseditRejectMode,
    /// Rej blbs near image edge limit
    ///
    /// Example value: `"2"`
    TesseditImageBorder,
    /// Reject any x\-ht lt or eq than this
    ///
    /// Example value: `"8"`
    MinSaneXHtPixels,
    /// \-1 \-> All pages, else specific page to process
    ///
    /// Example value: `"-1"`
    TesseditPageNumber,
    /// Run in parallel where possible
    ///
    /// Example value: `"0"`
    TesseditParallelize,
    /// Allows to include alternative symbols choices in the hOCR output\. Valid input values are 0, 1, 2 and 3\. 0 is the default value\. With 1 the alternative symbol choices per timestep are included\. With 2 the alternative symbol choices are accumulated per character\.
    ///
    /// Example value: `"0"`
    LstmChoiceMode,
    /// Debug data
    ///
    /// Example value: `"0"`
    TospDebugLevel,
    /// or should we use mean
    ///
    /// Example value: `"3"`
    TospEnoughSpaceSamplesForMedian,
    /// No\.samples reqd to reestimate for row
    ///
    /// Example value: `"10"`
    TospRedoKernLimit,
    /// No\.gaps reqd with 1 large gap to treat as a table
    ///
    /// Example value: `"40"`
    TospFewSamples,
    /// No\.gaps reqd with few cert spaces to use certs
    ///
    /// Example value: `"20"`
    TospShortRow,
    /// How to avoid being silly
    ///
    /// Example value: `"1"`
    TospSanityMethod,
    /// Pixel size of noise
    ///
    /// Example value: `"7"`
    TextordMaxNoiseSize,
    /// Baseline debug level
    ///
    /// Example value: `"0"`
    TextordBaselineDebug,
    /// Fraction of size for maxima
    ///
    /// Example value: `"10"`
    TextordNoiseSizefraction,
    /// Transitions for normal blob
    ///
    /// Example value: `"16"`
    TextordNoiseTranslimit,
    /// super norm blobs to save row
    ///
    /// Example value: `"1"`
    TextordNoiseSncount,
    /// Use ambigs for deciding whether to adapt to a character
    ///
    /// Example value: `"0"`
    UseAmbigsForAdaption,
    /// Use divisible blobs chopping
    ///
    /// Example value: `"1"`
    AllowBlobDivision,
    /// Prioritize blob division over chopping
    ///
    /// Example value: `"0"`
    PrioritizeDivision,
    /// Enable adaptive classifier
    ///
    /// Example value: `"1"`
    ClassifyEnableLearning,
    /// Character Normalized Matching
    ///
    /// Example value: `"0"`
    TessCnMatching,
    /// Baseline Normalized Matching
    ///
    /// Example value: `"0"`
    TessBnMatching,
    /// Enable adaptive classifier
    ///
    /// Example value: `"1"`
    ClassifyEnableAdaptiveMatcher,
    /// Use pre\-adapted classifier templates
    ///
    /// Example value: `"0"`
    ClassifyUsePreAdaptedTemplates,
    /// Save adapted templates to a file
    ///
    /// Example value: `"0"`
    ClassifySaveAdaptedTemplates,
    /// Enable match debugger
    ///
    /// Example value: `"0"`
    ClassifyEnableAdaptiveDebugger,
    /// Non\-linear stroke\-density normalization
    ///
    /// Example value: `"0"`
    ClassifyNonlinearNorm,
    /// Do not include character fragments in the results of the classifier
    ///
    /// Example value: `"1"`
    DisableCharacterFragments,
    /// Bring up graphical debugging windows for fragments training
    ///
    /// Example value: `"0"`
    ClassifyDebugCharacterFragments,
    /// Use two different windows for debugging the matching: One for the protos and one for the features\.
    ///
    /// Example value: `"0"`
    MatcherDebugSeparateWindows,
    /// Assume the input is numbers \[0\-9\]\.
    ///
    /// Example value: `"0"`
    ClassifyBlnNumericMode,
    /// Load system word dawg\.
    ///
    /// Example value: `"1"`
    LoadSystemDawg,
    /// Load frequent word dawg\.
    ///
    /// Example value: `"1"`
    LoadFreqDawg,
    /// Load unambiguous word dawg\.
    ///
    /// Example value: `"1"`
    LoadUnambigDawg,
    /// Load dawg with punctuation patterns\.
    ///
    /// Example value: `"1"`
    LoadPuncDawg,
    /// Load dawg with number patterns\.
    ///
    /// Example value: `"1"`
    LoadNumberDawg,
    /// Load dawg with special word bigrams\.
    ///
    /// Example value: `"1"`
    LoadBigramDawg,
    /// Use only the first UTF8 step of the given string when computing log probabilities\.
    ///
    /// Example value: `"0"`
    UseOnlyFirstUft8Step,
    /// Make AcceptableChoice\(\) always return false\. Useful when there is a need to explore all segmentations
    ///
    /// Example value: `"0"`
    StopperNoAcceptableChoices,
    /// Don't use any alphabetic\-specific tricks\. Set to true in the traineddata config file for scripts that are cursive or inherently fixed\-pitch
    ///
    /// Example value: `"0"`
    SegmentNonalphabeticScript,
    /// Save Document Words
    ///
    /// Example value: `"0"`
    SaveDocWords,
    /// Merge the fragments in the ratings matrix and delete them after merging
    ///
    /// Example value: `"1"`
    MergeFragmentsInMatrix,
    /// Associator Enable
    ///
    /// Example value: `"1"`
    WordrecEnableAssoc,
    /// force associator to run regardless of what enable\_assoc is\. This is used for CJK where component grouping is necessary\.
    ///
    /// Example value: `"0"`
    ForceWordAssoc,
    /// Chop enable
    ///
    /// Example value: `"1"`
    ChopEnable,
    /// Vertical creep
    ///
    /// Example value: `"0"`
    ChopVerticalCreep,
    /// Use new seam\_pile
    ///
    /// Example value: `"1"`
    ChopNewSeamPile,
    /// include fixed\-pitch heuristics in char segmentation
    ///
    /// Example value: `"0"`
    AssumeFixedPitchCharSegment,
    /// Only run OCR for words that had truth recorded in BlamerBundle
    ///
    /// Example value: `"0"`
    WordrecSkipNoTruthWords,
    /// Print blamer debug messages
    ///
    /// Example value: `"0"`
    WordrecDebugBlamer,
    /// Try to set the blame for errors
    ///
    /// Example value: `"0"`
    WordrecRunBlamer,
    /// Save alternative paths found during chopping and segmentation search
    ///
    /// Example value: `"1"`
    SaveAltChoices,
    /// Turn on/off the use of character ngram model
    ///
    /// Example value: `"0"`
    LanguageModelNgramOn,
    /// Use only the first UTF8 step of the given string when computing log probabilities\.
    ///
    /// Example value: `"0"`
    LanguageModelNgramUseOnlyFirstUft8Step,
    /// Words are delimited by space
    ///
    /// Example value: `"1"`
    LanguageModelNgramSpaceDelimitedLanguage,
    /// Use sigmoidal score for certainty
    ///
    /// Example value: `"0"`
    LanguageModelUseSigmoidalCertainty,
    /// Take segmentation and labeling from box file
    ///
    /// Example value: `"0"`
    TesseditResegmentFromBoxes,
    /// Conversion of word/line box file to char box file
    ///
    /// Example value: `"0"`
    TesseditResegmentFromLineBoxes,
    /// Generate training data from boxed chars
    ///
    /// Example value: `"0"`
    TesseditTrainFromBoxes,
    /// Generate more boxes from boxed chars
    ///
    /// Example value: `"0"`
    TesseditMakeBoxesFromBoxes,
    /// Break input into lines and remap boxes if present
    ///
    /// Example value: `"0"`
    TesseditTrainLineRecognizer,
    /// Dump intermediate images made during page segmentation
    ///
    /// Example value: `"0"`
    TesseditDumpPagesegImages,
    /// Try inverting the image in \`LSTMRecognizeWord\`
    ///
    /// Example value: `"1"`
    TesseditDoInvert,
    /// Perform training for ambiguities
    ///
    /// Example value: `"0"`
    TesseditAmbigsTraining,
    /// Generate and print debug information for adaption
    ///
    /// Example value: `"0"`
    TesseditAdaptionDebug,
    /// Learn both character fragments \(as is done in the special low exposure mode\) as well as unfragmented characters\.
    ///
    /// Example value: `"0"`
    ApplyboxLearnCharsAndCharFragsMode,
    /// Each bounding box is assumed to contain ngrams\. Only learn the ngrams whose outlines overlap horizontally\.
    ///
    /// Example value: `"0"`
    ApplyboxLearnNgramsMode,
    /// Draw output words
    ///
    /// Example value: `"0"`
    TesseditDisplayOutwords,
    /// Dump char choices
    ///
    /// Example value: `"0"`
    TesseditDumpChoices,
    /// Print timing stats
    ///
    /// Example value: `"0"`
    TesseditTimingDebug,
    /// Try to improve fuzzy spaces
    ///
    /// Example value: `"1"`
    TesseditFixFuzzySpaces,
    /// Don't bother with word plausibility
    ///
    /// Example value: `"0"`
    TesseditUnrejAnyWd,
    /// Crunch double hyphens?
    ///
    /// Example value: `"1"`
    TesseditFixHyphens,
    /// Add words to the document dictionary
    ///
    /// Example value: `"1"`
    TesseditEnableDocDict,
    /// Output font info per char
    ///
    /// Example value: `"0"`
    TesseditDebugFonts,
    /// Block and Row stats
    ///
    /// Example value: `"0"`
    TesseditDebugBlockRejection,
    /// Enable correction based on the word bigram dictionary\.
    ///
    /// Example value: `"1"`
    TesseditEnableBigramCorrection,
    /// Enable single word correction based on the dictionary\.
    ///
    /// Example value: `"0"`
    TesseditEnableDictCorrection,
    /// Remove and conditionally reassign small outlines when they confuse layout analysis, determining diacritics vs noise
    ///
    /// Example value: `"1"`
    EnableNoiseRemoval,
    /// Do minimal rejection on pass 1 output
    ///
    /// Example value: `"0"`
    TesseditMinimalRejPass1,
    /// Test adaption criteria
    ///
    /// Example value: `"0"`
    TesseditTestAdaption,
    /// Test for point
    ///
    /// Example value: `"0"`
    TestPt,
    /// Run paragraph detection on the post\-text\-recognition \(more accurate\)
    ///
    /// Example value: `"1"`
    ParagraphTextBased,
    /// Use ratings matrix/beam search with lstm
    ///
    /// Example value: `"1"`
    LstmUseMatrix,
    /// Reduce rejection on good docs
    ///
    /// Example value: `"1"`
    TesseditGoodQualityUnrej,
    /// Reject spaces?
    ///
    /// Example value: `"1"`
    TesseditUseRejectSpaces,
    /// Only rej partially rejected words in block rejection
    ///
    /// Example value: `"1"`
    TesseditPreserveBlkRejPerfectWds,
    /// Only rej partially rejected words in row rejection
    ///
    /// Example value: `"1"`
    TesseditPreserveRowRejPerfectWds,
    /// Use word segmentation quality metric
    ///
    /// Example value: `"0"`
    TesseditDontBlkrejGoodWds,
    /// Use word segmentation quality metric
    ///
    /// Example value: `"0"`
    TesseditDontRowrejGoodWds,
    /// Apply row rejection to good docs
    ///
    /// Example value: `"1"`
    TesseditRowRejGoodDocs,
    /// Reject all bad quality wds
    ///
    /// Example value: `"1"`
    TesseditRejectBadQualWds,
    /// Page stats
    ///
    /// Example value: `"0"`
    TesseditDebugDocRejection,
    /// Output data to debug file
    ///
    /// Example value: `"0"`
    TesseditDebugQualityMetrics,
    /// unrej potential with no checks
    ///
    /// Example value: `"0"`
    BlandUnrej,
    /// Mark v\.bad words for tilde crunch
    ///
    /// Example value: `"0"`
    UnlvTildeCrunching,
    /// Add font info to hocr output
    ///
    /// Example value: `"0"`
    HocrFontInfo,
    /// Add coordinates for each character to hocr output
    ///
    /// Example value: `"0"`
    HocrCharBoxes,
    /// Before word crunch?
    ///
    /// Example value: `"1"`
    CrunchEarlyMergeTessFails,
    /// Take out ~^ early?
    ///
    /// Example value: `"0"`
    CrunchEarlyConvertBadUnlvChs,
    /// As it says
    ///
    /// Example value: `"1"`
    CrunchTerribleGarbage,
    /// Don't touch sensible strings
    ///
    /// Example value: `"1"`
    CrunchLeaveOkStrings,
    /// Use acceptability in okstring
    ///
    /// Example value: `"1"`
    CrunchAcceptOk,
    /// Don't pot crunch sensible strings
    ///
    /// Example value: `"0"`
    CrunchLeaveAcceptStrings,
    /// Fiddle alpha figures
    ///
    /// Example value: `"0"`
    CrunchIncludeNumerals,
    /// Reward punctuation joins
    ///
    /// Example value: `"0"`
    TesseditPreferJoinedPunct,
    /// Write block separators in output
    ///
    /// Example value: `"0"`
    TesseditWriteBlockSeparators,
    /// Write repetition char code
    ///
    /// Example value: `"0"`
    TesseditWriteRepCodes,
    /// Write \.unlv output file
    ///
    /// Example value: `"0"`
    TesseditWriteUnlv,
    /// Write \.txt output file
    ///
    /// Example value: `"0"`
    TesseditCreateTxt,
    /// Write \.html hOCR output file
    ///
    /// Example value: `"0"`
    TesseditCreateHocr,
    /// Write \.xml ALTO file
    ///
    /// Example value: `"0"`
    TesseditCreateAlto,
    /// Write \.box file for LSTM training
    ///
    /// Example value: `"0"`
    TesseditCreateLstmbox,
    /// Write \.tsv output file
    ///
    /// Example value: `"0"`
    TesseditCreateTsv,
    /// Write WordStr format \.box output file
    ///
    /// Example value: `"0"`
    TesseditCreateWordstrbox,
    /// Write \.pdf output file
    ///
    /// Example value: `"0"`
    TesseditCreatePdf,
    /// Create PDF with only one invisible text layer
    ///
    /// Example value: `"0"`
    TextonlyPdf,
    /// UNLV keep 1Il chars rejected
    ///
    /// Example value: `"0"`
    SuspectConstrain1Il,
    /// Only reject tess failures
    ///
    /// Example value: `"0"`
    TesseditMinimalRejection,
    /// Don't reject ANYTHING
    ///
    /// Example value: `"0"`
    TesseditZeroRejection,
    /// Make output have exactly one word per WERD
    ///
    /// Example value: `"0"`
    TesseditWordForWord,
    /// Don't reject ANYTHING AT ALL
    ///
    /// Example value: `"0"`
    TesseditZeroKelvinRejection,
    /// Adaption debug
    ///
    /// Example value: `"0"`
    TesseditRejectionDebug,
    /// Contextual 0O O0 flips
    ///
    /// Example value: `"1"`
    TesseditFlip0O,
    /// Use DOC dawg in 11l conf\. detector
    ///
    /// Example value: `"0"`
    RejTrustDocDawg,
    /// Use dictword test
    ///
    /// Example value: `"0"`
    Rej1IlUseDictWord,
    /// Don't double check
    ///
    /// Example value: `"1"`
    Rej1IlTrustPermuterType,
    /// Individual rejection control
    ///
    /// Example value: `"1"`
    RejUseTessAccepted,
    /// Individual rejection control
    ///
    /// Example value: `"1"`
    RejUseTessBlanks,
    /// Individual rejection control
    ///
    /// Example value: `"1"`
    RejUseGoodPerm,
    /// Extend permuter check
    ///
    /// Example value: `"0"`
    RejUseSensibleWd,
    /// Extend permuter check
    ///
    /// Example value: `"0"`
    RejAlphasInNumberPerm,
    /// Output text with boxes
    ///
    /// Example value: `"0"`
    TesseditCreateBoxfile,
    /// Capture the image from the IPE
    ///
    /// Example value: `"0"`
    TesseditWriteImages,
    /// Run interactively?
    ///
    /// Example value: `"0"`
    InteractiveDisplayMode,
    /// According to dict\_word
    ///
    /// Example value: `"1"`
    TesseditOverridePermuter,
    /// In multilingual mode use params model of the primary language
    ///
    /// Example value: `"0"`
    TesseditUsePrimaryParamsModel,
    /// Debug line finding
    ///
    /// Example value: `"0"`
    TextordTabfindShowVlines,
    /// Use CJK fixed pitch model
    ///
    /// Example value: `"0"`
    TextordUseCjkFpModel,
    /// Allow feature extractors to see the original outline
    ///
    /// Example value: `"0"`
    PolyAllowDetailedFx,
    /// Only initialize with the config file\. Useful if the instance is not going to be used for OCR but say only for layout analysis\.
    ///
    /// Example value: `"0"`
    TesseditInitConfigOnly,
    /// Turn on equation detector
    ///
    /// Example value: `"0"`
    TextordEquationDetect,
    /// Enable vertical detection
    ///
    /// Example value: `"1"`
    TextordTabfindVerticalText,
    /// Force using vertical text page mode
    ///
    /// Example value: `"0"`
    TextordTabfindForceVerticalText,
    /// Preserve multiple interword spaces
    ///
    /// Example value: `"0"`
    PreserveInterwordSpaces,
    /// Detect music staff and remove intersecting components
    ///
    /// Example value: `"1"`
    PagesegApplyMusicMask,
    /// Script has no xheight, so use a single mode
    ///
    /// Example value: `"0"`
    TextordSingleHeightMode,
    /// Space stats use prechopping?
    ///
    /// Example value: `"0"`
    TospOldToMethod,
    /// Constrain relative values of inter and intra\-word gaps for old\_to\_method\.
    ///
    /// Example value: `"0"`
    TospOldToConstrainSpKn,
    /// Block stats to use fixed pitch rows?
    ///
    /// Example value: `"1"`
    TospOnlyUsePropRows,
    /// Force word breaks on punct to break long lines in non\-space delimited langs
    ///
    /// Example value: `"0"`
    TospForceWordbreakOnPunct,
    /// Space stats use prechopping?
    ///
    /// Example value: `"0"`
    TospUsePreChopping,
    /// Fix suspected bug in old code
    ///
    /// Example value: `"0"`
    TospOldToBugFix,
    /// Only stat OBVIOUS spaces
    ///
    /// Example value: `"1"`
    TospBlockUseCertSpaces,
    /// Only stat OBVIOUS spaces
    ///
    /// Example value: `"1"`
    TospRowUseCertSpaces,
    /// Only stat OBVIOUS spaces
    ///
    /// Example value: `"1"`
    TospNarrowBlobsNotCert,
    /// Only stat OBVIOUS spaces
    ///
    /// Example value: `"1"`
    TospRowUseCertSpaces1,
    /// Use row alone when inadequate cert spaces
    ///
    /// Example value: `"1"`
    TospRecoveryIsolatedRowStats,
    /// Better guess
    ///
    /// Example value: `"0"`
    TospOnlySmallGapsForKern,
    /// Pass ANY flip to context?
    ///
    /// Example value: `"0"`
    TospAllFlipsFuzzy,
    /// Don't restrict kn\->sp fuzzy limit to tables
    ///
    /// Example value: `"1"`
    TospFuzzyLimitAll,
    /// Use within xht gap for wd breaks
    ///
    /// Example value: `"1"`
    TospStatsUseXhtGaps,
    /// Use within xht gap for wd breaks
    ///
    /// Example value: `"1"`
    TospUseXhtGaps,
    /// Only use within xht gap for wd breaks
    ///
    /// Example value: `"0"`
    TospOnlyUseXhtGaps,
    /// Don't chng kn to space next to punct
    ///
    /// Example value: `"0"`
    TospRule9TestPunct,
    /// Default flip
    ///
    /// Example value: `"1"`
    TospFlipFuzzKnToSp,
    /// Default flip
    ///
    /// Example value: `"1"`
    TospFlipFuzzSpToKn,
    /// Enable improvement heuristic
    ///
    /// Example value: `"0"`
    TospImproveThresh,
    /// Don't remove noise blobs
    ///
    /// Example value: `"0"`
    TextordNoRejects,
    /// Display unsorted blobs
    ///
    /// Example value: `"0"`
    TextordShowBlobs,
    /// Display unsorted blobs
    ///
    /// Example value: `"0"`
    TextordShowBoxes,
    /// Reject noise\-like words
    ///
    /// Example value: `"1"`
    TextordNoiseRejwords,
    /// Reject noise\-like rows
    ///
    /// Example value: `"1"`
    TextordNoiseRejrows,
    /// Debug row garbage detector
    ///
    /// Example value: `"0"`
    TextordNoiseDebug,
    /// Class str to debug learning
    ClassifyLearnDebugStr,
    /// A filename of user\-provided words\.
    UserWordsFile,
    /// A suffix of user\-provided words located in tessdata\.
    UserWordsSuffix,
    /// A filename of user\-provided patterns\.
    UserPatternsFile,
    /// A suffix of user\-provided patterns located in tessdata\.
    UserPatternsSuffix,
    /// Output file for ambiguities found in the dictionary
    OutputAmbigWordsFile,
    /// Word for which stopper debug information should be printed to stdout
    WordToDebug,
    /// Blacklist of chars not to recognize
    TesseditCharBlacklist,
    /// Whitelist of chars to recognize
    TesseditCharWhitelist,
    /// List of chars to override tessedit\_char\_blacklist
    TesseditCharUnblacklist,
    /// Write all parameters to the given file\.
    TesseditWriteParamsToFile,
    /// Exposure value follows this pattern in the image filename\. The name of the image files are expected to be in the form \[lang\]\.\[fontname\]\.exp\[num\]\.tif
    ///
    /// Example value: `".exp"`
    ApplyboxExposurePattern,
    /// Leading punctuation
    ///
    /// Example value: `"(\'`\""`
    ChsLeadingPunct,
    /// 1st Trailing punctuation
    ///
    /// Example value: `").,;:?!"`
    ChsTrailingPunct1,
    /// 2nd Trailing punctuation
    ///
    /// Example value: `")\'`\""`
    ChsTrailingPunct2,
    /// Non standard number of outlines
    ///
    /// Example value: `"%| "`
    OutlinesOdd,
    /// Non standard number of outlines
    ///
    /// Example value: `"ij!?%\":;"`
    Outlines2,
    /// Punct\. chs expected WITHIN numbers
    ///
    /// Example value: `".,"`
    NumericPunctuation,
    /// Output char for unidentified blobs
    ///
    /// Example value: `"|"`
    UnrecognisedChar,
    /// Allow NN to unrej
    ///
    /// Example value: `"-?*="`
    OkRepeatedChNonAlphanumWds,
    /// Il1 conflict set
    ///
    /// Example value: `"Il1[]"`
    ConflictSetIl1,
    /// Filename extension
    ///
    /// Example value: `".tif"`
    FileType,
    /// List of languages to load with this one
    TesseditLoadSublangs,
    /// Page separator \(default is form feed control character\)
    ///
    /// Example value: `"\u{c}"`
    PageSeparator,
    /// Character Normalization Range \.\.\.
    ///
    /// Example value: `"0.2"`
    ClassifyCharNormRange,
    /// Veto ratio between classifier ratings
    ///
    /// Example value: `"1.5"`
    ClassifyMaxRatingRatio,
    /// Veto difference between classifier certainties
    ///
    /// Example value: `"5.5"`
    ClassifyMaxCertaintyMargin,
    /// Good Match \(0\-1\)
    ///
    /// Example value: `"0.125"`
    MatcherGoodThreshold,
    /// Great Match \(0\-1\)
    ///
    /// Example value: `"0"`
    MatcherReliableAdaptiveResult,
    /// Perfect Match \(0\-1\)
    ///
    /// Example value: `"0.02"`
    MatcherPerfectThreshold,
    /// Bad Match Pad \(0\-1\)
    ///
    /// Example value: `"0.15"`
    MatcherBadMatchPad,
    /// New template margin \(0\-1\)
    ///
    /// Example value: `"0.1"`
    MatcherRatingMargin,
    /// Avg\. noise blob length
    ///
    /// Example value: `"12"`
    MatcherAvgNoiseSize,
    /// Maximum angle delta for prototype clustering
    ///
    /// Example value: `"0.015"`
    MatcherClusteringMaxAngleDelta,
    /// Penalty to apply when a non\-alnum is vertically out of its expected textline position
    ///
    /// Example value: `"0"`
    ClassifyMisfitJunkPenalty,
    /// Rating scaling factor
    ///
    /// Example value: `"1.5"`
    RatingScale,
    /// Certainty scaling factor
    ///
    /// Example value: `"20"`
    CertaintyScale,
    /// Scale factor for features not used
    ///
    /// Example value: `"0.00390625"`
    TesseditClassMissScale,
    /// Prune poor adapted results this much worse than best result
    ///
    /// Example value: `"2.5"`
    ClassifyAdaptedPruningFactor,
    /// Threshold at which classify\_adapted\_pruning\_factor starts
    ///
    /// Example value: `"-1"`
    ClassifyAdaptedPruningThreshold,
    /// Exclude fragments that do not look like whole characters from training and adaption
    ///
    /// Example value: `"-3"`
    ClassifyCharacterFragmentsGarbageCertaintyThreshold,
    /// Max large speckle size
    ///
    /// Example value: `"0.3"`
    SpeckleLargeMaxSize,
    /// Penalty to add to worst rating for noise
    ///
    /// Example value: `"10"`
    SpeckleRatingPenalty,
    /// Score penalty \(0\.1 = 10%\) added if there are subscripts or superscripts in a word, but it is otherwise OK\.
    ///
    /// Example value: `"0.125"`
    XheightPenaltySubscripts,
    /// Score penalty \(0\.1 = 10%\) added if an xheight is inconsistent\.
    ///
    /// Example value: `"0.25"`
    XheightPenaltyInconsistent,
    /// Score multiplier for word matches which have good case and are frequent in the given language \(lower is better\)\.
    ///
    /// Example value: `"1"`
    SegmentPenaltyDictFrequentWord,
    /// Score multiplier for word matches that have good case \(lower is better\)\.
    ///
    /// Example value: `"1.1"`
    SegmentPenaltyDictCaseOk,
    /// Default score multiplier for word matches, which may have case issues \(lower is better\)\.
    ///
    /// Example value: `"1.3125"`
    SegmentPenaltyDictCaseBad,
    /// Score multiplier for glyph fragment segmentations which do not match a dictionary word \(lower is better\)\.
    ///
    /// Example value: `"1.25"`
    SegmentPenaltyDictNonword,
    /// Score multiplier for poorly cased strings that are not in the dictionary and generally look like garbage \(lower is better\)\.
    ///
    /// Example value: `"1.5"`
    SegmentPenaltyGarbage,
    /// Certainty threshold for non\-dict words
    ///
    /// Example value: `"-2.5"`
    StopperNondictCertaintyBase,
    /// Reject certainty offset
    ///
    /// Example value: `"1"`
    StopperPhase2CertaintyRejectionOffset,
    /// Certainty to add for each dict char above small word size\.
    ///
    /// Example value: `"-0.5"`
    StopperCertaintyPerChar,
    /// Max certaintly variation allowed in a word \(in sigma\)
    ///
    /// Example value: `"3"`
    StopperAllowableCharacterBadness,
    /// Worst certainty for using pending dictionary
    ///
    /// Example value: `"0"`
    DocDictPendingThreshold,
    /// Worst certainty for words that can be inserted into the document dictionary
    ///
    /// Example value: `"-2.25"`
    DocDictCertaintyThreshold,
    /// Good blob limit
    ///
    /// Example value: `"-2.25"`
    TesseditCertaintyThreshold,
    /// Split length adjustment
    ///
    /// Example value: `"0.5"`
    ChopSplitDistKnob,
    /// Split overlap adjustment
    ///
    /// Example value: `"0.9"`
    ChopOverlapKnob,
    /// Split center adjustment
    ///
    /// Example value: `"0.15"`
    ChopCenterKnob,
    /// Split sharpness adjustment
    ///
    /// Example value: `"0.06"`
    ChopSharpnessKnob,
    /// Width change adjustment
    ///
    /// Example value: `"5"`
    ChopWidthChangeKnob,
    /// OK split limit
    ///
    /// Example value: `"100"`
    ChopOkSplit,
    /// Good split limit
    ///
    /// Example value: `"50"`
    ChopGoodSplit,
    /// Maximum character width\-to\-height ratio
    ///
    /// Example value: `"2"`
    SegsearchMaxCharWhRatio,
    /// To avoid overly small denominators use this as the floor of the probability returned by the ngram model\.
    ///
    /// Example value: `"1e-06"`
    LanguageModelNgramSmallProb,
    /// Average classifier score of a non\-matching unichar\.
    ///
    /// Example value: `"-40"`
    LanguageModelNgramNonmatchScore,
    /// Strength of the character ngram model relative to the character classifier
    ///
    /// Example value: `"0.03"`
    LanguageModelNgramScaleFactor,
    /// Factor to bring log\-probs into the same range as ratings when multiplied by outline length
    ///
    /// Example value: `"16"`
    LanguageModelNgramRatingFactor,
    /// Penalty for words not in the frequent word dictionary
    ///
    /// Example value: `"0.1"`
    LanguageModelPenaltyNonFreqDictWord,
    /// Penalty for non\-dictionary words
    ///
    /// Example value: `"0.15"`
    LanguageModelPenaltyNonDictWord,
    /// Penalty for inconsistent punctuation
    ///
    /// Example value: `"0.2"`
    LanguageModelPenaltyPunc,
    /// Penalty for inconsistent case
    ///
    /// Example value: `"0.1"`
    LanguageModelPenaltyCase,
    /// Penalty for inconsistent script
    ///
    /// Example value: `"0.5"`
    LanguageModelPenaltyScript,
    /// Penalty for inconsistent character type
    ///
    /// Example value: `"0.3"`
    LanguageModelPenaltyChartype,
    /// Penalty for inconsistent font
    ///
    /// Example value: `"0"`
    LanguageModelPenaltyFont,
    /// Penalty for inconsistent spacing
    ///
    /// Example value: `"0.05"`
    LanguageModelPenaltySpacing,
    /// Penalty increment
    ///
    /// Example value: `"0.01"`
    LanguageModelPenaltyIncrement,
    /// Hingepoint for base char certainty
    ///
    /// Example value: `"-8"`
    NoiseCertBasechar,
    /// Hingepoint for disjoint certainty
    ///
    /// Example value: `"-1"`
    NoiseCertDisjoint,
    /// Threshold for new punc char certainty
    ///
    /// Example value: `"-3"`
    NoiseCertPunc,
    /// Scaling on certainty diff from Hingepoint
    ///
    /// Example value: `"0.375"`
    NoiseCertFactor,
    /// good\_quality\_doc lte rejection limit
    ///
    /// Example value: `"0.08"`
    QualityRejPc,
    /// good\_quality\_doc gte good blobs limit
    ///
    /// Example value: `"0"`
    QualityBlobPc,
    /// good\_quality\_doc lte outline error limit
    ///
    /// Example value: `"1"`
    QualityOutlinePc,
    /// good\_quality\_doc gte good char limit
    ///
    /// Example value: `"0.95"`
    QualityCharPc,
    /// xcoord
    ///
    /// Example value: `"100000"`
    TestPtX,
    /// ycoord
    ///
    /// Example value: `"100000"`
    TestPtY,
    /// %rej allowed before rej whole doc
    ///
    /// Example value: `"65"`
    TesseditRejectDocPercent,
    /// %rej allowed before rej whole block
    ///
    /// Example value: `"45"`
    TesseditRejectBlockPercent,
    /// %rej allowed before rej whole row
    ///
    /// Example value: `"40"`
    TesseditRejectRowPercent,
    /// Number of row rejects in whole word rejects which prevents whole row rejection
    ///
    /// Example value: `"70"`
    TesseditWholeWdRejRowPercent,
    /// rej good doc wd if more than this fraction rejected
    ///
    /// Example value: `"1.1"`
    TesseditGoodDocStillRowrejWd,
    /// good\_quality\_doc gte good char limit
    ///
    /// Example value: `"1.1"`
    QualityRowrejPc,
    /// crunch rating lt this
    ///
    /// Example value: `"80"`
    CrunchTerribleRating,
    /// crunch garbage cert lt this
    ///
    /// Example value: `"-9"`
    CrunchPoorGarbageCert,
    /// crunch garbage rating lt this
    ///
    /// Example value: `"60"`
    CrunchPoorGarbageRate,
    /// POTENTIAL crunch rating lt this
    ///
    /// Example value: `"40"`
    CrunchPotPoorRate,
    /// POTENTIAL crunch cert lt this
    ///
    /// Example value: `"-8"`
    CrunchPotPoorCert,
    /// POTENTIAL crunch rating lt this
    ///
    /// Example value: `"60"`
    CrunchDelRating,
    /// POTENTIAL crunch cert lt this
    ///
    /// Example value: `"-10"`
    CrunchDelCert,
    /// Del if word ht lt xht x this
    ///
    /// Example value: `"0.7"`
    CrunchDelMinHt,
    /// Del if word ht gt xht x this
    ///
    /// Example value: `"3"`
    CrunchDelMaxHt,
    /// Del if word width lt xht x this
    ///
    /// Example value: `"3"`
    CrunchDelMinWidth,
    /// Del if word gt xht x this above bl
    ///
    /// Example value: `"1.5"`
    CrunchDelHighWord,
    /// Del if word gt xht x this below bl
    ///
    /// Example value: `"0.5"`
    CrunchDelLowWord,
    /// Small if lt xht x this
    ///
    /// Example value: `"0.6"`
    CrunchSmallOutlinesSize,
    /// Small if lt xht x this
    ///
    /// Example value: `"0.28"`
    FixspSmallOutlinesSize,
    /// How many times worse certainty does a superscript position glyph need to be for us to try classifying it as a char with a different baseline?
    ///
    /// Example value: `"2"`
    SuperscriptWorseCertainty,
    /// What reduction in badness do we think sufficient to choose a superscript over what we'd thought\.  For example, a value of 0\.6 means we want to reduce badness of certainty by at least 40%
    ///
    /// Example value: `"0.97"`
    SuperscriptBetteredCertainty,
    /// A superscript scaled down more than this is unbelievably small\.  For example, 0\.3 means we expect the font size to be no smaller than 30% of the text line font size\.
    ///
    /// Example value: `"0.4"`
    SuperscriptScaledownRatio,
    /// Maximum top of a character measured as a multiple of x\-height above the baseline for us to reconsider whether it's a subscript\.
    ///
    /// Example value: `"0.5"`
    SubscriptMaxYTop,
    /// Minimum bottom of a character measured as a multiple of x\-height above the baseline for us to reconsider whether it's a superscript\.
    ///
    /// Example value: `"0.3"`
    SuperscriptMinYBottom,
    /// Don't touch bad rating limit
    ///
    /// Example value: `"999.9"`
    SuspectRatingPerCh,
    /// Accept good rating limit
    ///
    /// Example value: `"-999.9"`
    SuspectAcceptRating,
    /// Aspect ratio dot/hyphen test
    ///
    /// Example value: `"1.5"`
    TesseditLowerFlipHyphen,
    /// Aspect ratio dot/hyphen test
    ///
    /// Example value: `"1.8"`
    TesseditUpperFlipHyphen,
    /// if >this fract
    ///
    /// Example value: `"0.85"`
    RejWholeOfMostlyRejectWordFract,
    /// Min acceptable orientation margin
    ///
    /// Example value: `"7"`
    MinOrientationMargin,
    /// Fraction of textlines deemed vertical to use vertical page mode
    ///
    /// Example value: `"0.5"`
    TextordTabfindVerticalTextRatio,
    /// Fraction of height used as a minimum gap for aligned blobs\.
    ///
    /// Example value: `"0.75"`
    TextordTabfindAlignedGapFraction,
    /// Factor for defining space threshold in terms of space and kern sizes
    ///
    /// Example value: `"2"`
    TospOldSpKnThFactor,
    /// how far between kern and space?
    ///
    /// Example value: `"0"`
    TospThresholdBias1,
    /// how far between kern and space?
    ///
    /// Example value: `"0"`
    TospThresholdBias2,
    /// Fract of xheight for narrow
    ///
    /// Example value: `"0.3"`
    TospNarrowFraction,
    /// narrow if w/h less than this
    ///
    /// Example value: `"0.48"`
    TospNarrowAspectRatio,
    /// Fract of xheight for wide
    ///
    /// Example value: `"0.52"`
    TospWideFraction,
    /// wide if w/h less than this
    ///
    /// Example value: `"0"`
    TospWideAspectRatio,
    /// Fract of xheight for fuzz sp
    ///
    /// Example value: `"0.6"`
    TospFuzzySpaceFactor,
    /// Fract of xheight for fuzz sp
    ///
    /// Example value: `"0.5"`
    TospFuzzySpaceFactor1,
    /// Fract of xheight for fuzz sp
    ///
    /// Example value: `"0.72"`
    TospFuzzySpaceFactor2,
    /// gap ratio to flip sp\->kern
    ///
    /// Example value: `"0.83"`
    TospGapFactor,
    /// gap ratio to flip kern\->sp
    ///
    /// Example value: `"2"`
    TospKernGapFactor1,
    /// gap ratio to flip kern\->sp
    ///
    /// Example value: `"1.3"`
    TospKernGapFactor2,
    /// gap ratio to flip kern\->sp
    ///
    /// Example value: `"2.5"`
    TospKernGapFactor3,
    /// xht multiplier
    ///
    /// Example value: `"-1"`
    TospIgnoreBigGaps,
    /// xht multiplier
    ///
    /// Example value: `"3.5"`
    TospIgnoreVeryBigGaps,
    /// rep gap multiplier for space
    ///
    /// Example value: `"1.6"`
    TospRepSpace,
    /// Fract of kerns reqd for isolated row stats
    ///
    /// Example value: `"0.65"`
    TospEnoughSmallGaps,
    /// Min difference of kn & sp in table
    ///
    /// Example value: `"2.25"`
    TospTableKnSpRatio,
    /// Expect spaces bigger than this
    ///
    /// Example value: `"0.33"`
    TospTableXhtSpRatio,
    /// Fuzzy if less than this
    ///
    /// Example value: `"3"`
    TospTableFuzzyKnSpRatio,
    /// New fuzzy kn alg
    ///
    /// Example value: `"0.5"`
    TospFuzzyKnFraction,
    /// New fuzzy sp alg
    ///
    /// Example value: `"0.5"`
    TospFuzzySpFraction,
    /// Don't trust spaces less than this time kn
    ///
    /// Example value: `"1.5"`
    TospMinSaneKnSp,
    /// Thresh guess \- mult kn by this
    ///
    /// Example value: `"2.2"`
    TospInitGuessKnMult,
    /// Thresh guess \- mult xht by this
    ///
    /// Example value: `"0.28"`
    TospInitGuessXhtMult,
    /// Multiplier on kn to limit thresh
    ///
    /// Example value: `"5"`
    TospMaxSaneKnThresh,
    /// Don't autoflip kn to sp when large separation
    ///
    /// Example value: `"0"`
    TospFlipCaution,
    /// Limit use of xht gap with large kns
    ///
    /// Example value: `"0.19"`
    TospLargeKerning,
    /// Limit use of xht gap with odd small kns
    ///
    /// Example value: `"-1"`
    TospDontFoolWithSmallKerns,
    /// Don't reduce box if the top left is non blank
    ///
    /// Example value: `"0"`
    TospNearLhEdge,
    /// Don't let sp minus kn get too small
    ///
    /// Example value: `"0.2"`
    TospSillyKnSpGap,
    /// How wide fuzzies need context
    ///
    /// Example value: `"0.75"`
    TospPassWideFuzzSpToContext,
    /// Fraction of bounding box for noise
    ///
    /// Example value: `"0.7"`
    TextordNoiseAreaRatio,
    /// Ile of sizes for xheight guess
    ///
    /// Example value: `"0.75"`
    TextordInitialxIle,
    /// Ile of sizes for xheight guess
    ///
    /// Example value: `"0.9"`
    TextordInitialascIle,
    /// Fraction of x for big t count
    ///
    /// Example value: `"0.5"`
    TextordNoiseSizelimit,
    /// Dot to norm ratio for deletion
    ///
    /// Example value: `"2"`
    TextordNoiseNormratio,
    /// xh fract height error for norm blobs
    ///
    /// Example value: `"0.2"`
    TextordNoiseSyfract,
    /// xh fract width error for norm blobs
    ///
    /// Example value: `"0.4"`
    TextordNoiseSxfract,
    /// Height fraction to discard outlines as speckle noise
    ///
    /// Example value: `"0.015625"`
    TextordNoiseHfract,
    /// Dot to norm ratio for deletion
    ///
    /// Example value: `"6"`
    TextordNoiseRowratio,
    /// Max baseline shift
    ///
    /// Example value: `"0"`
    TextordBlshiftMaxshift,
    /// Min size of baseline shift
    ///
    /// Example value: `"9.99"`
    TextordBlshiftXfraction,
}

impl Variable {
    /// Get the variable's name as used by Tesseract
    pub fn as_cstr(&self) -> &'static CStr {
        match self {
            Variable::ClassifyNumCpLevels => c"classify_num_cp_levels",
            Variable::TextordDotmatrixGap => c"textord_dotmatrix_gap",
            Variable::TextordDebugBlock => c"textord_debug_block",
            Variable::TextordPitchRange => c"textord_pitch_range",
            Variable::TextordWordsVetoPower => c"textord_words_veto_power",
            Variable::TextordTabfindShowStrokewidths => c"textord_tabfind_show_strokewidths",
            Variable::PitsyncLinearVersion => c"pitsync_linear_version",
            Variable::PitsyncFakeDepth => c"pitsync_fake_depth",
            Variable::OldblHoledLosscount => c"oldbl_holed_losscount",
            Variable::TextordSkewsmoothOffset => c"textord_skewsmooth_offset",
            Variable::TextordSkewsmoothOffset2 => c"textord_skewsmooth_offset2",
            Variable::TextordTestX => c"textord_test_x",
            Variable::TextordTestY => c"textord_test_y",
            Variable::TextordMinBlobsInRow => c"textord_min_blobs_in_row",
            Variable::TextordSplineMinblobs => c"textord_spline_minblobs",
            Variable::TextordSplineMedianwin => c"textord_spline_medianwin",
            Variable::TextordMaxBlobOverlaps => c"textord_max_blob_overlaps",
            Variable::TextordMinXheight => c"textord_min_xheight",
            Variable::TextordLmsLineTrials => c"textord_lms_line_trials",
            Variable::TextordTabfindShowImages => c"textord_tabfind_show_images",
            Variable::TextordFpChopError => c"textord_fp_chop_error",
            Variable::EdgesMaxChildrenPerOutline => c"edges_max_children_per_outline",
            Variable::EdgesMaxChildrenLayers => c"edges_max_children_layers",
            Variable::EdgesChildrenPerGrandchild => c"edges_children_per_grandchild",
            Variable::EdgesChildrenCountLimit => c"edges_children_count_limit",
            Variable::EdgesMinNonhole => c"edges_min_nonhole",
            Variable::EdgesPathareaRatio => c"edges_patharea_ratio",
            Variable::DevanagariSplitDebuglevel => c"devanagari_split_debuglevel",
            Variable::TextordTabfindShowPartitions => c"textord_tabfind_show_partitions",
            Variable::TextordDebugTabfind => c"textord_debug_tabfind",
            Variable::TextordDebugBugs => c"textord_debug_bugs",
            Variable::TextordTestregionLeft => c"textord_testregion_left",
            Variable::TextordTestregionTop => c"textord_testregion_top",
            Variable::TextordTestregionRight => c"textord_testregion_right",
            Variable::TextordTestregionBottom => c"textord_testregion_bottom",
            Variable::EditorImageXpos => c"editor_image_xpos",
            Variable::EditorImageYpos => c"editor_image_ypos",
            Variable::EditorImageMenuheight => c"editor_image_menuheight",
            Variable::EditorImageWordBbColor => c"editor_image_word_bb_color",
            Variable::EditorImageBlobBbColor => c"editor_image_blob_bb_color",
            Variable::EditorImageTextColor => c"editor_image_text_color",
            Variable::EditorDbwinXpos => c"editor_dbwin_xpos",
            Variable::EditorDbwinYpos => c"editor_dbwin_ypos",
            Variable::EditorDbwinHeight => c"editor_dbwin_height",
            Variable::EditorDbwinWidth => c"editor_dbwin_width",
            Variable::EditorWordXpos => c"editor_word_xpos",
            Variable::EditorWordYpos => c"editor_word_ypos",
            Variable::EditorWordHeight => c"editor_word_height",
            Variable::EditorWordWidth => c"editor_word_width",
            Variable::WordrecDisplaySplits => c"wordrec_display_splits",
            Variable::PolyDebug => c"poly_debug",
            Variable::PolyWideObjectsBetter => c"poly_wide_objects_better",
            Variable::WordrecDisplayAllBlobs => c"wordrec_display_all_blobs",
            Variable::WordrecBlobPause => c"wordrec_blob_pause",
            Variable::TextordFpChopping => c"textord_fp_chopping",
            Variable::TextordForceMakePropWords => c"textord_force_make_prop_words",
            Variable::TextordChopperTest => c"textord_chopper_test",
            Variable::TextordRestoreUnderlines => c"textord_restore_underlines",
            Variable::TextordShowInitialWords => c"textord_show_initial_words",
            Variable::TextordShowNewWords => c"textord_show_new_words",
            Variable::TextordShowFixedWords => c"textord_show_fixed_words",
            Variable::TextordBlocksallFixed => c"textord_blocksall_fixed",
            Variable::TextordBlocksallProp => c"textord_blocksall_prop",
            Variable::TextordBlocksallTesting => c"textord_blocksall_testing",
            Variable::TextordTestMode => c"textord_test_mode",
            Variable::TextordPitchScalebigwords => c"textord_pitch_scalebigwords",
            Variable::TextordAllProp => c"textord_all_prop",
            Variable::TextordDebugPitchTest => c"textord_debug_pitch_test",
            Variable::TextordDisablePitchTest => c"textord_disable_pitch_test",
            Variable::TextordFastPitchTest => c"textord_fast_pitch_test",
            Variable::TextordDebugPitchMetric => c"textord_debug_pitch_metric",
            Variable::TextordShowRowCuts => c"textord_show_row_cuts",
            Variable::TextordShowPageCuts => c"textord_show_page_cuts",
            Variable::TextordPitchCheat => c"textord_pitch_cheat",
            Variable::TextordBlockndocFixed => c"textord_blockndoc_fixed",
            Variable::TextordShowTables => c"textord_show_tables",
            Variable::TextordTablefindShowMark => c"textord_tablefind_show_mark",
            Variable::TextordTablefindShowStats => c"textord_tablefind_show_stats",
            Variable::TextordTablefindRecognizeTables => c"textord_tablefind_recognize_tables",
            Variable::TextordTabfindShowInitialtabs => c"textord_tabfind_show_initialtabs",
            Variable::TextordTabfindShowFinaltabs => c"textord_tabfind_show_finaltabs",
            Variable::TextordTabfindOnlyStrokewidths => c"textord_tabfind_only_strokewidths",
            Variable::TextordReallyOldXheight => c"textord_really_old_xheight",
            Variable::TextordOldblDebug => c"textord_oldbl_debug",
            Variable::TextordDebugBaselines => c"textord_debug_baselines",
            Variable::TextordOldblParadef => c"textord_oldbl_paradef",
            Variable::TextordOldblSplitSplines => c"textord_oldbl_split_splines",
            Variable::TextordOldblMergeParts => c"textord_oldbl_merge_parts",
            Variable::OldblCorrfix => c"oldbl_corrfix",
            Variable::OldblXhfix => c"oldbl_xhfix",
            Variable::TextordOcropusMode => c"textord_ocropus_mode",
            Variable::TextordHeavyNr => c"textord_heavy_nr",
            Variable::TextordShowInitialRows => c"textord_show_initial_rows",
            Variable::TextordShowParallelRows => c"textord_show_parallel_rows",
            Variable::TextordShowExpandedRows => c"textord_show_expanded_rows",
            Variable::TextordShowFinalRows => c"textord_show_final_rows",
            Variable::TextordShowFinalBlobs => c"textord_show_final_blobs",
            Variable::TextordTestLandscape => c"textord_test_landscape",
            Variable::TextordParallelBaselines => c"textord_parallel_baselines",
            Variable::TextordStraightBaselines => c"textord_straight_baselines",
            Variable::TextordOldBaselines => c"textord_old_baselines",
            Variable::TextordOldXheight => c"textord_old_xheight",
            Variable::TextordFixXheightBug => c"textord_fix_xheight_bug",
            Variable::TextordFixMakerowBug => c"textord_fix_makerow_bug",
            Variable::TextordDebugXheights => c"textord_debug_xheights",
            Variable::TextordBiasedSkewcalc => c"textord_biased_skewcalc",
            Variable::TextordInterpolatingSkew => c"textord_interpolating_skew",
            Variable::TextordNewInitialXheight => c"textord_new_initial_xheight",
            Variable::TextordDebugBlob => c"textord_debug_blob",
            Variable::GapmapDebug => c"gapmap_debug",
            Variable::GapmapUseEnds => c"gapmap_use_ends",
            Variable::GapmapNoIsolatedQuanta => c"gapmap_no_isolated_quanta",
            Variable::EdgesUseNewOutlineComplexity => c"edges_use_new_outline_complexity",
            Variable::EdgesDebug => c"edges_debug",
            Variable::EdgesChildrenFix => c"edges_children_fix",
            Variable::TextordShowFixedCuts => c"textord_show_fixed_cuts",
            Variable::DevanagariSplitDebugimage => c"devanagari_split_debugimage",
            Variable::TextordTabfindShowInitialPartitions => {
                c"textord_tabfind_show_initial_partitions"
            }
            Variable::TextordTabfindShowRejectBlobs => c"textord_tabfind_show_reject_blobs",
            Variable::TextordTabfindShowColumns => c"textord_tabfind_show_columns",
            Variable::TextordTabfindShowBlocks => c"textord_tabfind_show_blocks",
            Variable::TextordTabfindFindTables => c"textord_tabfind_find_tables",
            Variable::TextordSpaceSizeIsVariable => c"textord_space_size_is_variable",
            Variable::TextordDebugPrintable => c"textord_debug_printable",
            Variable::EquationdetectSaveBiImage => c"equationdetect_save_bi_image",
            Variable::EquationdetectSaveSptImage => c"equationdetect_save_spt_image",
            Variable::EquationdetectSaveSeedImage => c"equationdetect_save_seed_image",
            Variable::EquationdetectSaveMergedImage => c"equationdetect_save_merged_image",
            Variable::StreamFilelist => c"stream_filelist",
            Variable::DebugFile => c"debug_file",
            Variable::Dotproduct => c"dotproduct",
            Variable::ClassifyFontName => c"classify_font_name",
            Variable::FxDebugfile => c"fx_debugfile",
            Variable::EditorImageWinName => c"editor_image_win_name",
            Variable::EditorDbwinName => c"editor_dbwin_name",
            Variable::EditorWordName => c"editor_word_name",
            Variable::DocumentTitle => c"document_title",
            Variable::ClassifyPicoFeatureLength => c"classify_pico_feature_length",
            Variable::ClassifyNormAdjMidpoint => c"classify_norm_adj_midpoint",
            Variable::ClassifyNormAdjCurl => c"classify_norm_adj_curl",
            Variable::ClassifyMinSlope => c"classify_min_slope",
            Variable::ClassifyMaxSlope => c"classify_max_slope",
            Variable::ClassifyCpAnglePadLoose => c"classify_cp_angle_pad_loose",
            Variable::ClassifyCpAnglePadMedium => c"classify_cp_angle_pad_medium",
            Variable::ClassifyCpAnglePadTight => c"classify_cp_angle_pad_tight",
            Variable::ClassifyCpEndPadLoose => c"classify_cp_end_pad_loose",
            Variable::ClassifyCpEndPadMedium => c"classify_cp_end_pad_medium",
            Variable::ClassifyCpEndPadTight => c"classify_cp_end_pad_tight",
            Variable::ClassifyCpSidePadLoose => c"classify_cp_side_pad_loose",
            Variable::ClassifyCpSidePadMedium => c"classify_cp_side_pad_medium",
            Variable::ClassifyCpSidePadTight => c"classify_cp_side_pad_tight",
            Variable::ClassifyPpAnglePad => c"classify_pp_angle_pad",
            Variable::ClassifyPpEndPad => c"classify_pp_end_pad",
            Variable::ClassifyPpSidePad => c"classify_pp_side_pad",
            Variable::TextordUnderlineOffset => c"textord_underline_offset",
            Variable::TextordWordstatsSmoothFactor => c"textord_wordstats_smooth_factor",
            Variable::TextordWidthSmoothFactor => c"textord_width_smooth_factor",
            Variable::TextordWordsWidthIle => c"textord_words_width_ile",
            Variable::TextordWordsMaxspace => c"textord_words_maxspace",
            Variable::TextordWordsDefaultMaxspace => c"textord_words_default_maxspace",
            Variable::TextordWordsDefaultMinspace => c"textord_words_default_minspace",
            Variable::TextordWordsMinMinspace => c"textord_words_min_minspace",
            Variable::TextordWordsDefaultNonspace => c"textord_words_default_nonspace",
            Variable::TextordWordsInitialLower => c"textord_words_initial_lower",
            Variable::TextordWordsInitialUpper => c"textord_words_initial_upper",
            Variable::TextordWordsMinlarge => c"textord_words_minlarge",
            Variable::TextordWordsPitchsdThreshold => c"textord_words_pitchsd_threshold",
            Variable::TextordWordsDefFixed => c"textord_words_def_fixed",
            Variable::TextordWordsDefProp => c"textord_words_def_prop",
            Variable::TextordPitchRowsimilarity => c"textord_pitch_rowsimilarity",
            Variable::WordsInitialLower => c"words_initial_lower",
            Variable::WordsInitialUpper => c"words_initial_upper",
            Variable::WordsDefaultPropNonspace => c"words_default_prop_nonspace",
            Variable::WordsDefaultFixedSpace => c"words_default_fixed_space",
            Variable::WordsDefaultFixedLimit => c"words_default_fixed_limit",
            Variable::TextordWordsDefiniteSpread => c"textord_words_definite_spread",
            Variable::TextordSpacesizeRatiofp => c"textord_spacesize_ratiofp",
            Variable::TextordSpacesizeRatioprop => c"textord_spacesize_ratioprop",
            Variable::TextordFpiqrRatio => c"textord_fpiqr_ratio",
            Variable::TextordMaxPitchIqr => c"textord_max_pitch_iqr",
            Variable::TextordFpMinWidth => c"textord_fp_min_width",
            Variable::TextordProjectionScale => c"textord_projection_scale",
            Variable::TextordBalanceFactor => c"textord_balance_factor",
            Variable::TextordTabvectorVerticalGapFraction => {
                c"textord_tabvector_vertical_gap_fraction"
            }
            Variable::TextordTabvectorVerticalBoxRatio => c"textord_tabvector_vertical_box_ratio",
            Variable::PitsyncJoinedEdge => c"pitsync_joined_edge",
            Variable::PitsyncOffsetFreecutFraction => c"pitsync_offset_freecut_fraction",
            Variable::OldblXhfract => c"oldbl_xhfract",
            Variable::OldblDotErrorSize => c"oldbl_dot_error_size",
            Variable::TextordOldblJumplimit => c"textord_oldbl_jumplimit",
            Variable::TextordSplineShiftFraction => c"textord_spline_shift_fraction",
            Variable::TextordSplineOutlierFraction => c"textord_spline_outlier_fraction",
            Variable::TextordSkewIle => c"textord_skew_ile",
            Variable::TextordSkewLag => c"textord_skew_lag",
            Variable::TextordLinespaceIqrlimit => c"textord_linespace_iqrlimit",
            Variable::TextordWidthLimit => c"textord_width_limit",
            Variable::TextordChopWidth => c"textord_chop_width",
            Variable::TextordExpansionFactor => c"textord_expansion_factor",
            Variable::TextordOverlapX => c"textord_overlap_x",
            Variable::TextordMinxh => c"textord_minxh",
            Variable::TextordMinLinesize => c"textord_min_linesize",
            Variable::TextordExcessBlobsize => c"textord_excess_blobsize",
            Variable::TextordOccupancyThreshold => c"textord_occupancy_threshold",
            Variable::TextordUnderlineWidth => c"textord_underline_width",
            Variable::TextordMinBlobHeightFraction => c"textord_min_blob_height_fraction",
            Variable::TextordXheightModeFraction => c"textord_xheight_mode_fraction",
            Variable::TextordAscheightModeFraction => c"textord_ascheight_mode_fraction",
            Variable::TextordDescheightModeFraction => c"textord_descheight_mode_fraction",
            Variable::TextordAscxRatioMin => c"textord_ascx_ratio_min",
            Variable::TextordAscxRatioMax => c"textord_ascx_ratio_max",
            Variable::TextordDescxRatioMin => c"textord_descx_ratio_min",
            Variable::TextordDescxRatioMax => c"textord_descx_ratio_max",
            Variable::TextordXheightErrorMargin => c"textord_xheight_error_margin",
            Variable::GapmapBigGaps => c"gapmap_big_gaps",
            Variable::TextordFpChopSnap => c"textord_fp_chop_snap",
            Variable::EdgesChildarea => c"edges_childarea",
            Variable::EdgesBoxarea => c"edges_boxarea",
            Variable::TextordUnderlineThreshold => c"textord_underline_threshold",
            Variable::AmbigsDebugLevel => c"ambigs_debug_level",
            Variable::ClassifyDebugLevel => c"classify_debug_level",
            Variable::ClassifyNormMethod => c"classify_norm_method",
            Variable::MatcherDebugLevel => c"matcher_debug_level",
            Variable::MatcherDebugFlags => c"matcher_debug_flags",
            Variable::ClassifyLearningDebugLevel => c"classify_learning_debug_level",
            Variable::MatcherPermanentClassesMin => c"matcher_permanent_classes_min",
            Variable::MatcherMinExamplesForPrototyping => c"matcher_min_examples_for_prototyping",
            Variable::MatcherSufficientExamplesForPrototyping => {
                c"matcher_sufficient_examples_for_prototyping"
            }
            Variable::ClassifyAdaptProtoThreshold => c"classify_adapt_proto_threshold",
            Variable::ClassifyAdaptFeatureThreshold => c"classify_adapt_feature_threshold",
            Variable::ClassifyClassPrunerThreshold => c"classify_class_pruner_threshold",
            Variable::ClassifyClassPrunerMultiplier => c"classify_class_pruner_multiplier",
            Variable::ClassifyCpCutoffStrength => c"classify_cp_cutoff_strength",
            Variable::ClassifyIntegerMatcherMultiplier => c"classify_integer_matcher_multiplier",
            Variable::DawgDebugLevel => c"dawg_debug_level",
            Variable::HyphenDebugLevel => c"hyphen_debug_level",
            Variable::StopperSmallwordSize => c"stopper_smallword_size",
            Variable::StopperDebugLevel => c"stopper_debug_level",
            Variable::TesseditTruncateWordchoiceLog => c"tessedit_truncate_wordchoice_log",
            Variable::MaxPermuterAttempts => c"max_permuter_attempts",
            Variable::RepairUnchoppedBlobs => c"repair_unchopped_blobs",
            Variable::ChopDebug => c"chop_debug",
            Variable::ChopSplitLength => c"chop_split_length",
            Variable::ChopSameDistance => c"chop_same_distance",
            Variable::ChopMinOutlinePoints => c"chop_min_outline_points",
            Variable::ChopSeamPileSize => c"chop_seam_pile_size",
            Variable::ChopInsideAngle => c"chop_inside_angle",
            Variable::ChopMinOutlineArea => c"chop_min_outline_area",
            Variable::ChopCenteredMaxwidth => c"chop_centered_maxwidth",
            Variable::ChopXyWeight => c"chop_x_y_weight",
            Variable::WordrecDebugLevel => c"wordrec_debug_level",
            Variable::WordrecMaxJoinChunks => c"wordrec_max_join_chunks",
            Variable::SegsearchDebugLevel => c"segsearch_debug_level",
            Variable::SegsearchMaxPainPoints => c"segsearch_max_pain_points",
            Variable::SegsearchMaxFutileClassifications => c"segsearch_max_futile_classifications",
            Variable::LanguageModelDebugLevel => c"language_model_debug_level",
            Variable::LanguageModelNgramOrder => c"language_model_ngram_order",
            Variable::LanguageModelViterbiListMaxNumPrunable => {
                c"language_model_viterbi_list_max_num_prunable"
            }
            Variable::LanguageModelViterbiListMaxSize => c"language_model_viterbi_list_max_size",
            Variable::LanguageModelMinCompoundLength => c"language_model_min_compound_length",
            Variable::WordrecDisplaySegmentations => c"wordrec_display_segmentations",
            Variable::TesseditPagesegMode => c"tessedit_pageseg_mode",
            Variable::TesseditOcrEngineMode => c"tessedit_ocr_engine_mode",
            Variable::PagesegDevanagariSplitStrategy => c"pageseg_devanagari_split_strategy",
            Variable::OcrDevanagariSplitStrategy => c"ocr_devanagari_split_strategy",
            Variable::BidiDebug => c"bidi_debug",
            Variable::ApplyboxDebug => c"applybox_debug",
            Variable::ApplyboxPage => c"applybox_page",
            Variable::TesseditBigramDebug => c"tessedit_bigram_debug",
            Variable::DebugNoiseRemoval => c"debug_noise_removal",
            Variable::NoiseMaxperblob => c"noise_maxperblob",
            Variable::NoiseMaxperword => c"noise_maxperword",
            Variable::DebugXHtLevel => c"debug_x_ht_level",
            Variable::QualityMinInitialAlphasReqd => c"quality_min_initial_alphas_reqd",
            Variable::TesseditTessAdaptionMode => c"tessedit_tess_adaption_mode",
            Variable::MultilangDebugLevel => c"multilang_debug_level",
            Variable::ParagraphDebugLevel => c"paragraph_debug_level",
            Variable::TesseditPreserveMinWdLen => c"tessedit_preserve_min_wd_len",
            Variable::CrunchRatingMax => c"crunch_rating_max",
            Variable::CrunchPotIndicators => c"crunch_pot_indicators",
            Variable::CrunchLeaveLcStrings => c"crunch_leave_lc_strings",
            Variable::CrunchLeaveUcStrings => c"crunch_leave_uc_strings",
            Variable::CrunchLongRepetitions => c"crunch_long_repetitions",
            Variable::CrunchDebug => c"crunch_debug",
            Variable::FixspNonNoiseLimit => c"fixsp_non_noise_limit",
            Variable::FixspDoneMode => c"fixsp_done_mode",
            Variable::DebugFixSpaceLevel => c"debug_fix_space_level",
            Variable::XHtAcceptanceTolerance => c"x_ht_acceptance_tolerance",
            Variable::XHtMinChange => c"x_ht_min_change",
            Variable::SuperscriptDebug => c"superscript_debug",
            Variable::JpgQuality => c"jpg_quality",
            Variable::UserDefinedDpi => c"user_defined_dpi",
            Variable::MinCharactersToTry => c"min_characters_to_try",
            Variable::SuspectLevel => c"suspect_level",
            Variable::SuspectShortWords => c"suspect_short_words",
            Variable::TesseditRejectMode => c"tessedit_reject_mode",
            Variable::TesseditImageBorder => c"tessedit_image_border",
            Variable::MinSaneXHtPixels => c"min_sane_x_ht_pixels",
            Variable::TesseditPageNumber => c"tessedit_page_number",
            Variable::TesseditParallelize => c"tessedit_parallelize",
            Variable::LstmChoiceMode => c"lstm_choice_mode",
            Variable::TospDebugLevel => c"tosp_debug_level",
            Variable::TospEnoughSpaceSamplesForMedian => c"tosp_enough_space_samples_for_median",
            Variable::TospRedoKernLimit => c"tosp_redo_kern_limit",
            Variable::TospFewSamples => c"tosp_few_samples",
            Variable::TospShortRow => c"tosp_short_row",
            Variable::TospSanityMethod => c"tosp_sanity_method",
            Variable::TextordMaxNoiseSize => c"textord_max_noise_size",
            Variable::TextordBaselineDebug => c"textord_baseline_debug",
            Variable::TextordNoiseSizefraction => c"textord_noise_sizefraction",
            Variable::TextordNoiseTranslimit => c"textord_noise_translimit",
            Variable::TextordNoiseSncount => c"textord_noise_sncount",
            Variable::UseAmbigsForAdaption => c"use_ambigs_for_adaption",
            Variable::AllowBlobDivision => c"allow_blob_division",
            Variable::PrioritizeDivision => c"prioritize_division",
            Variable::ClassifyEnableLearning => c"classify_enable_learning",
            Variable::TessCnMatching => c"tess_cn_matching",
            Variable::TessBnMatching => c"tess_bn_matching",
            Variable::ClassifyEnableAdaptiveMatcher => c"classify_enable_adaptive_matcher",
            Variable::ClassifyUsePreAdaptedTemplates => c"classify_use_pre_adapted_templates",
            Variable::ClassifySaveAdaptedTemplates => c"classify_save_adapted_templates",
            Variable::ClassifyEnableAdaptiveDebugger => c"classify_enable_adaptive_debugger",
            Variable::ClassifyNonlinearNorm => c"classify_nonlinear_norm",
            Variable::DisableCharacterFragments => c"disable_character_fragments",
            Variable::ClassifyDebugCharacterFragments => c"classify_debug_character_fragments",
            Variable::MatcherDebugSeparateWindows => c"matcher_debug_separate_windows",
            Variable::ClassifyBlnNumericMode => c"classify_bln_numeric_mode",
            Variable::LoadSystemDawg => c"load_system_dawg",
            Variable::LoadFreqDawg => c"load_freq_dawg",
            Variable::LoadUnambigDawg => c"load_unambig_dawg",
            Variable::LoadPuncDawg => c"load_punc_dawg",
            Variable::LoadNumberDawg => c"load_number_dawg",
            Variable::LoadBigramDawg => c"load_bigram_dawg",
            Variable::UseOnlyFirstUft8Step => c"use_only_first_uft8_step",
            Variable::StopperNoAcceptableChoices => c"stopper_no_acceptable_choices",
            Variable::SegmentNonalphabeticScript => c"segment_nonalphabetic_script",
            Variable::SaveDocWords => c"save_doc_words",
            Variable::MergeFragmentsInMatrix => c"merge_fragments_in_matrix",
            Variable::WordrecEnableAssoc => c"wordrec_enable_assoc",
            Variable::ForceWordAssoc => c"force_word_assoc",
            Variable::ChopEnable => c"chop_enable",
            Variable::ChopVerticalCreep => c"chop_vertical_creep",
            Variable::ChopNewSeamPile => c"chop_new_seam_pile",
            Variable::AssumeFixedPitchCharSegment => c"assume_fixed_pitch_char_segment",
            Variable::WordrecSkipNoTruthWords => c"wordrec_skip_no_truth_words",
            Variable::WordrecDebugBlamer => c"wordrec_debug_blamer",
            Variable::WordrecRunBlamer => c"wordrec_run_blamer",
            Variable::SaveAltChoices => c"save_alt_choices",
            Variable::LanguageModelNgramOn => c"language_model_ngram_on",
            Variable::LanguageModelNgramUseOnlyFirstUft8Step => {
                c"language_model_ngram_use_only_first_uft8_step"
            }
            Variable::LanguageModelNgramSpaceDelimitedLanguage => {
                c"language_model_ngram_space_delimited_language"
            }
            Variable::LanguageModelUseSigmoidalCertainty => {
                c"language_model_use_sigmoidal_certainty"
            }
            Variable::TesseditResegmentFromBoxes => c"tessedit_resegment_from_boxes",
            Variable::TesseditResegmentFromLineBoxes => c"tessedit_resegment_from_line_boxes",
            Variable::TesseditTrainFromBoxes => c"tessedit_train_from_boxes",
            Variable::TesseditMakeBoxesFromBoxes => c"tessedit_make_boxes_from_boxes",
            Variable::TesseditTrainLineRecognizer => c"tessedit_train_line_recognizer",
            Variable::TesseditDumpPagesegImages => c"tessedit_dump_pageseg_images",
            Variable::TesseditDoInvert => c"tessedit_do_invert",
            Variable::TesseditAmbigsTraining => c"tessedit_ambigs_training",
            Variable::TesseditAdaptionDebug => c"tessedit_adaption_debug",
            Variable::ApplyboxLearnCharsAndCharFragsMode => {
                c"applybox_learn_chars_and_char_frags_mode"
            }
            Variable::ApplyboxLearnNgramsMode => c"applybox_learn_ngrams_mode",
            Variable::TesseditDisplayOutwords => c"tessedit_display_outwords",
            Variable::TesseditDumpChoices => c"tessedit_dump_choices",
            Variable::TesseditTimingDebug => c"tessedit_timing_debug",
            Variable::TesseditFixFuzzySpaces => c"tessedit_fix_fuzzy_spaces",
            Variable::TesseditUnrejAnyWd => c"tessedit_unrej_any_wd",
            Variable::TesseditFixHyphens => c"tessedit_fix_hyphens",
            Variable::TesseditEnableDocDict => c"tessedit_enable_doc_dict",
            Variable::TesseditDebugFonts => c"tessedit_debug_fonts",
            Variable::TesseditDebugBlockRejection => c"tessedit_debug_block_rejection",
            Variable::TesseditEnableBigramCorrection => c"tessedit_enable_bigram_correction",
            Variable::TesseditEnableDictCorrection => c"tessedit_enable_dict_correction",
            Variable::EnableNoiseRemoval => c"enable_noise_removal",
            Variable::TesseditMinimalRejPass1 => c"tessedit_minimal_rej_pass1",
            Variable::TesseditTestAdaption => c"tessedit_test_adaption",
            Variable::TestPt => c"test_pt",
            Variable::ParagraphTextBased => c"paragraph_text_based",
            Variable::LstmUseMatrix => c"lstm_use_matrix",
            Variable::TesseditGoodQualityUnrej => c"tessedit_good_quality_unrej",
            Variable::TesseditUseRejectSpaces => c"tessedit_use_reject_spaces",
            Variable::TesseditPreserveBlkRejPerfectWds => c"tessedit_preserve_blk_rej_perfect_wds",
            Variable::TesseditPreserveRowRejPerfectWds => c"tessedit_preserve_row_rej_perfect_wds",
            Variable::TesseditDontBlkrejGoodWds => c"tessedit_dont_blkrej_good_wds",
            Variable::TesseditDontRowrejGoodWds => c"tessedit_dont_rowrej_good_wds",
            Variable::TesseditRowRejGoodDocs => c"tessedit_row_rej_good_docs",
            Variable::TesseditRejectBadQualWds => c"tessedit_reject_bad_qual_wds",
            Variable::TesseditDebugDocRejection => c"tessedit_debug_doc_rejection",
            Variable::TesseditDebugQualityMetrics => c"tessedit_debug_quality_metrics",
            Variable::BlandUnrej => c"bland_unrej",
            Variable::UnlvTildeCrunching => c"unlv_tilde_crunching",
            Variable::HocrFontInfo => c"hocr_font_info",
            Variable::HocrCharBoxes => c"hocr_char_boxes",
            Variable::CrunchEarlyMergeTessFails => c"crunch_early_merge_tess_fails",
            Variable::CrunchEarlyConvertBadUnlvChs => c"crunch_early_convert_bad_unlv_chs",
            Variable::CrunchTerribleGarbage => c"crunch_terrible_garbage",
            Variable::CrunchLeaveOkStrings => c"crunch_leave_ok_strings",
            Variable::CrunchAcceptOk => c"crunch_accept_ok",
            Variable::CrunchLeaveAcceptStrings => c"crunch_leave_accept_strings",
            Variable::CrunchIncludeNumerals => c"crunch_include_numerals",
            Variable::TesseditPreferJoinedPunct => c"tessedit_prefer_joined_punct",
            Variable::TesseditWriteBlockSeparators => c"tessedit_write_block_separators",
            Variable::TesseditWriteRepCodes => c"tessedit_write_rep_codes",
            Variable::TesseditWriteUnlv => c"tessedit_write_unlv",
            Variable::TesseditCreateTxt => c"tessedit_create_txt",
            Variable::TesseditCreateHocr => c"tessedit_create_hocr",
            Variable::TesseditCreateAlto => c"tessedit_create_alto",
            Variable::TesseditCreateLstmbox => c"tessedit_create_lstmbox",
            Variable::TesseditCreateTsv => c"tessedit_create_tsv",
            Variable::TesseditCreateWordstrbox => c"tessedit_create_wordstrbox",
            Variable::TesseditCreatePdf => c"tessedit_create_pdf",
            Variable::TextonlyPdf => c"textonly_pdf",
            Variable::SuspectConstrain1Il => c"suspect_constrain_1Il",
            Variable::TesseditMinimalRejection => c"tessedit_minimal_rejection",
            Variable::TesseditZeroRejection => c"tessedit_zero_rejection",
            Variable::TesseditWordForWord => c"tessedit_word_for_word",
            Variable::TesseditZeroKelvinRejection => c"tessedit_zero_kelvin_rejection",
            Variable::TesseditRejectionDebug => c"tessedit_rejection_debug",
            Variable::TesseditFlip0O => c"tessedit_flip_0O",
            Variable::RejTrustDocDawg => c"rej_trust_doc_dawg",
            Variable::Rej1IlUseDictWord => c"rej_1Il_use_dict_word",
            Variable::Rej1IlTrustPermuterType => c"rej_1Il_trust_permuter_type",
            Variable::RejUseTessAccepted => c"rej_use_tess_accepted",
            Variable::RejUseTessBlanks => c"rej_use_tess_blanks",
            Variable::RejUseGoodPerm => c"rej_use_good_perm",
            Variable::RejUseSensibleWd => c"rej_use_sensible_wd",
            Variable::RejAlphasInNumberPerm => c"rej_alphas_in_number_perm",
            Variable::TesseditCreateBoxfile => c"tessedit_create_boxfile",
            Variable::TesseditWriteImages => c"tessedit_write_images",
            Variable::InteractiveDisplayMode => c"interactive_display_mode",
            Variable::TesseditOverridePermuter => c"tessedit_override_permuter",
            Variable::TesseditUsePrimaryParamsModel => c"tessedit_use_primary_params_model",
            Variable::TextordTabfindShowVlines => c"textord_tabfind_show_vlines",
            Variable::TextordUseCjkFpModel => c"textord_use_cjk_fp_model",
            Variable::PolyAllowDetailedFx => c"poly_allow_detailed_fx",
            Variable::TesseditInitConfigOnly => c"tessedit_init_config_only",
            Variable::TextordEquationDetect => c"textord_equation_detect",
            Variable::TextordTabfindVerticalText => c"textord_tabfind_vertical_text",
            Variable::TextordTabfindForceVerticalText => c"textord_tabfind_force_vertical_text",
            Variable::PreserveInterwordSpaces => c"preserve_interword_spaces",
            Variable::PagesegApplyMusicMask => c"pageseg_apply_music_mask",
            Variable::TextordSingleHeightMode => c"textord_single_height_mode",
            Variable::TospOldToMethod => c"tosp_old_to_method",
            Variable::TospOldToConstrainSpKn => c"tosp_old_to_constrain_sp_kn",
            Variable::TospOnlyUsePropRows => c"tosp_only_use_prop_rows",
            Variable::TospForceWordbreakOnPunct => c"tosp_force_wordbreak_on_punct",
            Variable::TospUsePreChopping => c"tosp_use_pre_chopping",
            Variable::TospOldToBugFix => c"tosp_old_to_bug_fix",
            Variable::TospBlockUseCertSpaces => c"tosp_block_use_cert_spaces",
            Variable::TospRowUseCertSpaces => c"tosp_row_use_cert_spaces",
            Variable::TospNarrowBlobsNotCert => c"tosp_narrow_blobs_not_cert",
            Variable::TospRowUseCertSpaces1 => c"tosp_row_use_cert_spaces1",
            Variable::TospRecoveryIsolatedRowStats => c"tosp_recovery_isolated_row_stats",
            Variable::TospOnlySmallGapsForKern => c"tosp_only_small_gaps_for_kern",
            Variable::TospAllFlipsFuzzy => c"tosp_all_flips_fuzzy",
            Variable::TospFuzzyLimitAll => c"tosp_fuzzy_limit_all",
            Variable::TospStatsUseXhtGaps => c"tosp_stats_use_xht_gaps",
            Variable::TospUseXhtGaps => c"tosp_use_xht_gaps",
            Variable::TospOnlyUseXhtGaps => c"tosp_only_use_xht_gaps",
            Variable::TospRule9TestPunct => c"tosp_rule_9_test_punct",
            Variable::TospFlipFuzzKnToSp => c"tosp_flip_fuzz_kn_to_sp",
            Variable::TospFlipFuzzSpToKn => c"tosp_flip_fuzz_sp_to_kn",
            Variable::TospImproveThresh => c"tosp_improve_thresh",
            Variable::TextordNoRejects => c"textord_no_rejects",
            Variable::TextordShowBlobs => c"textord_show_blobs",
            Variable::TextordShowBoxes => c"textord_show_boxes",
            Variable::TextordNoiseRejwords => c"textord_noise_rejwords",
            Variable::TextordNoiseRejrows => c"textord_noise_rejrows",
            Variable::TextordNoiseDebug => c"textord_noise_debug",
            Variable::ClassifyLearnDebugStr => c"classify_learn_debug_str",
            Variable::UserWordsFile => c"user_words_file",
            Variable::UserWordsSuffix => c"user_words_suffix",
            Variable::UserPatternsFile => c"user_patterns_file",
            Variable::UserPatternsSuffix => c"user_patterns_suffix",
            Variable::OutputAmbigWordsFile => c"output_ambig_words_file",
            Variable::WordToDebug => c"word_to_debug",
            Variable::TesseditCharBlacklist => c"tessedit_char_blacklist",
            Variable::TesseditCharWhitelist => c"tessedit_char_whitelist",
            Variable::TesseditCharUnblacklist => c"tessedit_char_unblacklist",
            Variable::TesseditWriteParamsToFile => c"tessedit_write_params_to_file",
            Variable::ApplyboxExposurePattern => c"applybox_exposure_pattern",
            Variable::ChsLeadingPunct => c"chs_leading_punct",
            Variable::ChsTrailingPunct1 => c"chs_trailing_punct1",
            Variable::ChsTrailingPunct2 => c"chs_trailing_punct2",
            Variable::OutlinesOdd => c"outlines_odd",
            Variable::Outlines2 => c"outlines_2",
            Variable::NumericPunctuation => c"numeric_punctuation",
            Variable::UnrecognisedChar => c"unrecognised_char",
            Variable::OkRepeatedChNonAlphanumWds => c"ok_repeated_ch_non_alphanum_wds",
            Variable::ConflictSetIl1 => c"conflict_set_I_l_1",
            Variable::FileType => c"file_type",
            Variable::TesseditLoadSublangs => c"tessedit_load_sublangs",
            Variable::PageSeparator => c"page_separator",
            Variable::ClassifyCharNormRange => c"classify_char_norm_range",
            Variable::ClassifyMaxRatingRatio => c"classify_max_rating_ratio",
            Variable::ClassifyMaxCertaintyMargin => c"classify_max_certainty_margin",
            Variable::MatcherGoodThreshold => c"matcher_good_threshold",
            Variable::MatcherReliableAdaptiveResult => c"matcher_reliable_adaptive_result",
            Variable::MatcherPerfectThreshold => c"matcher_perfect_threshold",
            Variable::MatcherBadMatchPad => c"matcher_bad_match_pad",
            Variable::MatcherRatingMargin => c"matcher_rating_margin",
            Variable::MatcherAvgNoiseSize => c"matcher_avg_noise_size",
            Variable::MatcherClusteringMaxAngleDelta => c"matcher_clustering_max_angle_delta",
            Variable::ClassifyMisfitJunkPenalty => c"classify_misfit_junk_penalty",
            Variable::RatingScale => c"rating_scale",
            Variable::CertaintyScale => c"certainty_scale",
            Variable::TesseditClassMissScale => c"tessedit_class_miss_scale",
            Variable::ClassifyAdaptedPruningFactor => c"classify_adapted_pruning_factor",
            Variable::ClassifyAdaptedPruningThreshold => c"classify_adapted_pruning_threshold",
            Variable::ClassifyCharacterFragmentsGarbageCertaintyThreshold => {
                c"classify_character_fragments_garbage_certainty_threshold"
            }
            Variable::SpeckleLargeMaxSize => c"speckle_large_max_size",
            Variable::SpeckleRatingPenalty => c"speckle_rating_penalty",
            Variable::XheightPenaltySubscripts => c"xheight_penalty_subscripts",
            Variable::XheightPenaltyInconsistent => c"xheight_penalty_inconsistent",
            Variable::SegmentPenaltyDictFrequentWord => c"segment_penalty_dict_frequent_word",
            Variable::SegmentPenaltyDictCaseOk => c"segment_penalty_dict_case_ok",
            Variable::SegmentPenaltyDictCaseBad => c"segment_penalty_dict_case_bad",
            Variable::SegmentPenaltyDictNonword => c"segment_penalty_dict_nonword",
            Variable::SegmentPenaltyGarbage => c"segment_penalty_garbage",
            Variable::StopperNondictCertaintyBase => c"stopper_nondict_certainty_base",
            Variable::StopperPhase2CertaintyRejectionOffset => {
                c"stopper_phase2_certainty_rejection_offset"
            }
            Variable::StopperCertaintyPerChar => c"stopper_certainty_per_char",
            Variable::StopperAllowableCharacterBadness => c"stopper_allowable_character_badness",
            Variable::DocDictPendingThreshold => c"doc_dict_pending_threshold",
            Variable::DocDictCertaintyThreshold => c"doc_dict_certainty_threshold",
            Variable::TesseditCertaintyThreshold => c"tessedit_certainty_threshold",
            Variable::ChopSplitDistKnob => c"chop_split_dist_knob",
            Variable::ChopOverlapKnob => c"chop_overlap_knob",
            Variable::ChopCenterKnob => c"chop_center_knob",
            Variable::ChopSharpnessKnob => c"chop_sharpness_knob",
            Variable::ChopWidthChangeKnob => c"chop_width_change_knob",
            Variable::ChopOkSplit => c"chop_ok_split",
            Variable::ChopGoodSplit => c"chop_good_split",
            Variable::SegsearchMaxCharWhRatio => c"segsearch_max_char_wh_ratio",
            Variable::LanguageModelNgramSmallProb => c"language_model_ngram_small_prob",
            Variable::LanguageModelNgramNonmatchScore => c"language_model_ngram_nonmatch_score",
            Variable::LanguageModelNgramScaleFactor => c"language_model_ngram_scale_factor",
            Variable::LanguageModelNgramRatingFactor => c"language_model_ngram_rating_factor",
            Variable::LanguageModelPenaltyNonFreqDictWord => {
                c"language_model_penalty_non_freq_dict_word"
            }
            Variable::LanguageModelPenaltyNonDictWord => c"language_model_penalty_non_dict_word",
            Variable::LanguageModelPenaltyPunc => c"language_model_penalty_punc",
            Variable::LanguageModelPenaltyCase => c"language_model_penalty_case",
            Variable::LanguageModelPenaltyScript => c"language_model_penalty_script",
            Variable::LanguageModelPenaltyChartype => c"language_model_penalty_chartype",
            Variable::LanguageModelPenaltyFont => c"language_model_penalty_font",
            Variable::LanguageModelPenaltySpacing => c"language_model_penalty_spacing",
            Variable::LanguageModelPenaltyIncrement => c"language_model_penalty_increment",
            Variable::NoiseCertBasechar => c"noise_cert_basechar",
            Variable::NoiseCertDisjoint => c"noise_cert_disjoint",
            Variable::NoiseCertPunc => c"noise_cert_punc",
            Variable::NoiseCertFactor => c"noise_cert_factor",
            Variable::QualityRejPc => c"quality_rej_pc",
            Variable::QualityBlobPc => c"quality_blob_pc",
            Variable::QualityOutlinePc => c"quality_outline_pc",
            Variable::QualityCharPc => c"quality_char_pc",
            Variable::TestPtX => c"test_pt_x",
            Variable::TestPtY => c"test_pt_y",
            Variable::TesseditRejectDocPercent => c"tessedit_reject_doc_percent",
            Variable::TesseditRejectBlockPercent => c"tessedit_reject_block_percent",
            Variable::TesseditRejectRowPercent => c"tessedit_reject_row_percent",
            Variable::TesseditWholeWdRejRowPercent => c"tessedit_whole_wd_rej_row_percent",
            Variable::TesseditGoodDocStillRowrejWd => c"tessedit_good_doc_still_rowrej_wd",
            Variable::QualityRowrejPc => c"quality_rowrej_pc",
            Variable::CrunchTerribleRating => c"crunch_terrible_rating",
            Variable::CrunchPoorGarbageCert => c"crunch_poor_garbage_cert",
            Variable::CrunchPoorGarbageRate => c"crunch_poor_garbage_rate",
            Variable::CrunchPotPoorRate => c"crunch_pot_poor_rate",
            Variable::CrunchPotPoorCert => c"crunch_pot_poor_cert",
            Variable::CrunchDelRating => c"crunch_del_rating",
            Variable::CrunchDelCert => c"crunch_del_cert",
            Variable::CrunchDelMinHt => c"crunch_del_min_ht",
            Variable::CrunchDelMaxHt => c"crunch_del_max_ht",
            Variable::CrunchDelMinWidth => c"crunch_del_min_width",
            Variable::CrunchDelHighWord => c"crunch_del_high_word",
            Variable::CrunchDelLowWord => c"crunch_del_low_word",
            Variable::CrunchSmallOutlinesSize => c"crunch_small_outlines_size",
            Variable::FixspSmallOutlinesSize => c"fixsp_small_outlines_size",
            Variable::SuperscriptWorseCertainty => c"superscript_worse_certainty",
            Variable::SuperscriptBetteredCertainty => c"superscript_bettered_certainty",
            Variable::SuperscriptScaledownRatio => c"superscript_scaledown_ratio",
            Variable::SubscriptMaxYTop => c"subscript_max_y_top",
            Variable::SuperscriptMinYBottom => c"superscript_min_y_bottom",
            Variable::SuspectRatingPerCh => c"suspect_rating_per_ch",
            Variable::SuspectAcceptRating => c"suspect_accept_rating",
            Variable::TesseditLowerFlipHyphen => c"tessedit_lower_flip_hyphen",
            Variable::TesseditUpperFlipHyphen => c"tessedit_upper_flip_hyphen",
            Variable::RejWholeOfMostlyRejectWordFract => c"rej_whole_of_mostly_reject_word_fract",
            Variable::MinOrientationMargin => c"min_orientation_margin",
            Variable::TextordTabfindVerticalTextRatio => c"textord_tabfind_vertical_text_ratio",
            Variable::TextordTabfindAlignedGapFraction => c"textord_tabfind_aligned_gap_fraction",
            Variable::TospOldSpKnThFactor => c"tosp_old_sp_kn_th_factor",
            Variable::TospThresholdBias1 => c"tosp_threshold_bias1",
            Variable::TospThresholdBias2 => c"tosp_threshold_bias2",
            Variable::TospNarrowFraction => c"tosp_narrow_fraction",
            Variable::TospNarrowAspectRatio => c"tosp_narrow_aspect_ratio",
            Variable::TospWideFraction => c"tosp_wide_fraction",
            Variable::TospWideAspectRatio => c"tosp_wide_aspect_ratio",
            Variable::TospFuzzySpaceFactor => c"tosp_fuzzy_space_factor",
            Variable::TospFuzzySpaceFactor1 => c"tosp_fuzzy_space_factor1",
            Variable::TospFuzzySpaceFactor2 => c"tosp_fuzzy_space_factor2",
            Variable::TospGapFactor => c"tosp_gap_factor",
            Variable::TospKernGapFactor1 => c"tosp_kern_gap_factor1",
            Variable::TospKernGapFactor2 => c"tosp_kern_gap_factor2",
            Variable::TospKernGapFactor3 => c"tosp_kern_gap_factor3",
            Variable::TospIgnoreBigGaps => c"tosp_ignore_big_gaps",
            Variable::TospIgnoreVeryBigGaps => c"tosp_ignore_very_big_gaps",
            Variable::TospRepSpace => c"tosp_rep_space",
            Variable::TospEnoughSmallGaps => c"tosp_enough_small_gaps",
            Variable::TospTableKnSpRatio => c"tosp_table_kn_sp_ratio",
            Variable::TospTableXhtSpRatio => c"tosp_table_xht_sp_ratio",
            Variable::TospTableFuzzyKnSpRatio => c"tosp_table_fuzzy_kn_sp_ratio",
            Variable::TospFuzzyKnFraction => c"tosp_fuzzy_kn_fraction",
            Variable::TospFuzzySpFraction => c"tosp_fuzzy_sp_fraction",
            Variable::TospMinSaneKnSp => c"tosp_min_sane_kn_sp",
            Variable::TospInitGuessKnMult => c"tosp_init_guess_kn_mult",
            Variable::TospInitGuessXhtMult => c"tosp_init_guess_xht_mult",
            Variable::TospMaxSaneKnThresh => c"tosp_max_sane_kn_thresh",
            Variable::TospFlipCaution => c"tosp_flip_caution",
            Variable::TospLargeKerning => c"tosp_large_kerning",
            Variable::TospDontFoolWithSmallKerns => c"tosp_dont_fool_with_small_kerns",
            Variable::TospNearLhEdge => c"tosp_near_lh_edge",
            Variable::TospSillyKnSpGap => c"tosp_silly_kn_sp_gap",
            Variable::TospPassWideFuzzSpToContext => c"tosp_pass_wide_fuzz_sp_to_context",
            Variable::TextordNoiseAreaRatio => c"textord_noise_area_ratio",
            Variable::TextordInitialxIle => c"textord_initialx_ile",
            Variable::TextordInitialascIle => c"textord_initialasc_ile",
            Variable::TextordNoiseSizelimit => c"textord_noise_sizelimit",
            Variable::TextordNoiseNormratio => c"textord_noise_normratio",
            Variable::TextordNoiseSyfract => c"textord_noise_syfract",
            Variable::TextordNoiseSxfract => c"textord_noise_sxfract",
            Variable::TextordNoiseHfract => c"textord_noise_hfract",
            Variable::TextordNoiseRowratio => c"textord_noise_rowratio",
            Variable::TextordBlshiftMaxshift => c"textord_blshift_maxshift",
            Variable::TextordBlshiftXfraction => c"textord_blshift_xfraction",
        }
    }
}
