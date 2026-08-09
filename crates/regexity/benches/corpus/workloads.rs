//! Fixed curated workloads and comparison matchers.

use std::sync::OnceLock;

use super::super::benchmark_scenario::Scenario;
use super::support::{
    ComparisonScenario, EngineArm, Model, run_bytes, run_pcre2, run_reference, run_str,
};
#[cfg(have_re2)]
use super::support::{Re2, run_re2};

fn haystack_0() -> &'static str {
    include_str!("inputs/haystack_0.txt")
}
fn haystack_1() -> &'static str {
    include_str!("inputs/haystack_1.txt")
}
fn haystack_2() -> &'static str {
    include_str!("inputs/haystack_2.txt")
}
fn haystack_3() -> &'static str {
    include_str!("inputs/haystack_3.txt")
}
fn haystack_4() -> &'static str {
    include_str!("inputs/haystack_4.txt")
}
fn haystack_5() -> &'static str {
    include_str!("inputs/haystack_5.txt")
}
fn haystack_6() -> &'static str {
    include_str!("inputs/haystack_6.txt")
}
fn haystack_7() -> &'static str {
    include_str!("inputs/haystack_7.txt")
}
fn haystack_8() -> &'static str {
    include_str!("inputs/haystack_8.txt")
}
fn haystack_9() -> &'static str {
    include_str!("inputs/haystack_9.txt")
}
fn haystack_10() -> &'static str {
    include_str!("inputs/haystack_10.txt")
}
fn haystack_11() -> &'static str {
    include_str!("inputs/haystack_11.txt")
}
fn haystack_12() -> &'static str {
    include_str!("inputs/haystack_12.txt")
}
fn haystack_13() -> &'static str {
    include_str!("inputs/haystack_13.txt")
}
fn haystack_14() -> &'static str {
    include_str!("inputs/haystack_14.txt")
}
fn haystack_15() -> &'static str {
    include_str!("inputs/haystack_15.txt")
}
fn haystack_16() -> &'static str {
    include_str!("inputs/haystack_16.txt")
}
fn haystack_17() -> &'static str {
    include_str!("inputs/haystack_17.txt")
}
fn haystack_18() -> &'static str {
    include_str!("inputs/haystack_18.txt")
}
fn haystack_19() -> &'static str {
    include_str!("inputs/haystack_19.txt")
}
fn haystack_20() -> &'static str {
    include_str!("inputs/haystack_20.txt")
}
fn haystack_21() -> &'static str {
    include_str!("inputs/haystack_21.txt")
}
fn haystack_22() -> &'static str {
    include_str!("inputs/haystack_22.txt")
}
fn haystack_23() -> &'static str {
    include_str!("inputs/haystack_23.txt")
}

regexity::regex!(Case0, "Sherlock Holmes", bytes);
regexity::regex!(Case1, "Sherlock Holmes", bytes, case_insensitive);
regexity::regex!(Case2, "Шерлок Холмс");
regexity::regex!(Case3, "Шерлок Холмс", case_insensitive);
regexity::regex!(Case4, "夏洛克·福尔摩斯");
regexity::regex!(
    Case5,
    "Sherlock Holmes|John Watson|Irene Adler|Inspector Lestrade|Professor Moriarty",
    bytes
);
regexity::regex!(
    Case6,
    "Sherlock Holmes|John Watson|Irene Adler|Inspector Lestrade|Professor Moriarty",
    bytes,
    case_insensitive
);
regexity::regex!(
    Case7,
    "Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти"
);
regexity::regex!(
    Case8,
    "Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти",
    case_insensitive
);
regexity::regex!(
    Case9,
    "夏洛克·福尔摩斯|约翰华生|阿德勒|雷斯垂德|莫里亚蒂教授"
);
regexity::regex!(
    Case10,
    "((19\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d01[0123]\\d|20\\d\\d01[0123]\\d|19\\d\\d02[0123]\\d|20\\d\\d02[0123]\\d|19\\d\\d03[0123]\\d|20\\d\\d03[0123]\\d|19\\d\\d04[0123]\\d|20\\d\\d04[0123]\\d|19\\d\\d05[0123]\\d|20\\d\\d05[0123]\\d|19\\d\\d06[0123]\\d|20\\d\\d06[0123]\\d|19\\d\\d07[0123]\\d|20\\d\\d07[0123]\\d|19\\d\\d08[0123]\\d|20\\d\\d08[0123]\\d|19\\d\\d09[0123]\\d|20\\d\\d09[0123]\\d|19\\d\\d10[0123]\\d|20\\d\\d10[0123]\\d|19\\d\\d11[0123]\\d|20\\d\\d11[0123]\\d|19\\d\\d12[0123]\\d|20\\d\\d12[0123]\\d|19\\d\\d01|20\\d\\d01|19\\d\\d02|20\\d\\d02|19\\d\\d03|20\\d\\d03|19\\d\\d04|20\\d\\d04|19\\d\\d05|20\\d\\d05|19\\d\\d06|20\\d\\d06|19\\d\\d07|20\\d\\d07|19\\d\\d08|20\\d\\d08|19\\d\\d09|20\\d\\d09|19\\d\\d10|20\\d\\d10|19\\d\\d11|20\\d\\d11|19\\d\\d12|20\\d\\d12|(-?(:[1-9][0-9]*)?[0-9]{4})-(1[0-2]|0[1-9])-(3[01]|0[1-9]|[12][0-9])T(2[0-3]|[01][0-9]):([0-5][0-9]):([0-5][0-9])(?:[.,]+([0-9]+))?((?:Z|[+-](?:2[0-3]|[01][0-9]):[0-5][0-9]))?)|((((\\d{1,2}):(\\d{1,2})(:(\\d{1,2}))?([.,](\\d{1,6}))?\\s*(a.m.|am|p.m.|pm)?\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)?)|((\\d{1,2})\\s*(a.m.|am|p.m.|pm)\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)*))|(19\\d\\d|20\\d\\d)|(first|second|third|fourth|fifth|sixth|seventh|eighth|nineth|tenth)|(\\d+)(st|th|rd|nd)?|(monday|tuesday|wednesday|thursday|friday|saturday|sunday|mandag|tirsdag|onsdag|torsdag|fredag|lordag|sondag|mon|tue|tues|wed|thu|thur|thurs|fri|sat|sun|man|tir|tirs|ons|tor|tors|fre|lor|son)|(january|february|march|april|may|june|july|august|september|october|november|december|enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre|januar|februar|marts|april|maj|juni|juli|august|september|oktober|november|december|jan[.\\s]|ene[.\\s]|feb[.\\s]|mar[.\\s]|apr[.\\s]|abr[.\\s]|may[.\\s]|maj[.\\s]|jun[.\\s]|jul[.\\s]|aug[.\\s]|ago[.\\s]|sep[^A-Za-z]|sept[.\\s]|oct[.\\s]|okt[.\\s]|nov[.\\s]|dec[.\\s]|dic[.\\s])|([/:\\-,.\\s_+@]+)|(next|last)|(due|by|on|during|standard|daylight|savings|time|date|dated|of|to|through|between|until|at|day)){1,1})",
    bytes,
    case_insensitive
);
regexity::regex!(
    Case11,
    "((19\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d01[0123]\\d|20\\d\\d01[0123]\\d|19\\d\\d02[0123]\\d|20\\d\\d02[0123]\\d|19\\d\\d03[0123]\\d|20\\d\\d03[0123]\\d|19\\d\\d04[0123]\\d|20\\d\\d04[0123]\\d|19\\d\\d05[0123]\\d|20\\d\\d05[0123]\\d|19\\d\\d06[0123]\\d|20\\d\\d06[0123]\\d|19\\d\\d07[0123]\\d|20\\d\\d07[0123]\\d|19\\d\\d08[0123]\\d|20\\d\\d08[0123]\\d|19\\d\\d09[0123]\\d|20\\d\\d09[0123]\\d|19\\d\\d10[0123]\\d|20\\d\\d10[0123]\\d|19\\d\\d11[0123]\\d|20\\d\\d11[0123]\\d|19\\d\\d12[0123]\\d|20\\d\\d12[0123]\\d|19\\d\\d01|20\\d\\d01|19\\d\\d02|20\\d\\d02|19\\d\\d03|20\\d\\d03|19\\d\\d04|20\\d\\d04|19\\d\\d05|20\\d\\d05|19\\d\\d06|20\\d\\d06|19\\d\\d07|20\\d\\d07|19\\d\\d08|20\\d\\d08|19\\d\\d09|20\\d\\d09|19\\d\\d10|20\\d\\d10|19\\d\\d11|20\\d\\d11|19\\d\\d12|20\\d\\d12|(-?(:[1-9][0-9]*)?[0-9]{4})-(1[0-2]|0[1-9])-(3[01]|0[1-9]|[12][0-9])T(2[0-3]|[01][0-9]):([0-5][0-9]):([0-5][0-9])(?:[.,]+([0-9]+))?((?:Z|[+-](?:2[0-3]|[01][0-9]):[0-5][0-9]))?)|((((\\d{1,2}):(\\d{1,2})(:(\\d{1,2}))?([.,](\\d{1,6}))?\\s*(a.m.|am|p.m.|pm)?\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)?)|((\\d{1,2})\\s*(a.m.|am|p.m.|pm)\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)*))|(19\\d\\d|20\\d\\d)|(first|second|third|fourth|fifth|sixth|seventh|eighth|nineth|tenth)|(\\d+)(st|th|rd|nd)?|(monday|tuesday|wednesday|thursday|friday|saturday|sunday|mandag|tirsdag|onsdag|torsdag|fredag|lordag|sondag|mon|tue|tues|wed|thu|thur|thurs|fri|sat|sun|man|tir|tirs|ons|tor|tors|fre|lor|son)|(january|february|march|april|may|june|july|august|september|october|november|december|enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre|januar|februar|marts|april|maj|juni|juli|august|september|oktober|november|december|jan[.\\s]|ene[.\\s]|feb[.\\s]|mar[.\\s]|apr[.\\s]|abr[.\\s]|may[.\\s]|maj[.\\s]|jun[.\\s]|jul[.\\s]|aug[.\\s]|ago[.\\s]|sep[^A-Za-z]|sept[.\\s]|oct[.\\s]|okt[.\\s]|nov[.\\s]|dec[.\\s]|dic[.\\s])|([/:\\-,.\\s_+@]+)|(next|last)|(due|by|on|during|standard|daylight|savings|time|date|dated|of|to|through|between|until|at|day)){1,1})",
    case_insensitive
);
regexity::regex!(
    Case12,
    "(\\s*)((?:# [Nn][Oo][Qq][Aa])(?::\\s?(([A-Z]+[0-9]+(?:[,\\s]+)?)+))?)",
    bytes
);
regexity::regex!(
    Case13,
    "(?:# [Nn][Oo][Qq][Aa])(?::\\s?(([A-Z]+[0-9]+(?:[,\\s]+)?)+))?",
    bytes
);
regexity::regex!(
    Case14,
    "(?:(\\r\\n|\\r|\\n))|(?:([\\t\\v\\f ]+))|(?:((?:(?:(?://.*(?:\\r\\n|\\r|\\n))|(?:/\\*.*?\\*/))\\s*)+))|(?:([0-9]+(?:_[0-9]+)*\\.[0-9]+(?:_[0-9]+)*[eE][+-]?[0-9]+(?:_[0-9]+)*))|(?:([0-9]+(?:_[0-9]+)*\\.[0-9]+(?:_[0-9]+)*))|(?:([0-9]+(?:_[0-9]+)*'[bodh][0-9a-fA-FxzXZ]+(?:_[0-9a-fA-FxzXZ]+)*))|(?:([0-9]+(?:_[0-9]+)*))|(?:('[01xzXZ]))|(?:(\\-:))|(?:(\\->))|(?:(\\+:))|(?:(\\+=|-=|\\*=|/=|%=|&=|\\|=|\\^=|<<=|>>=|<<<=|>>>=))|(?:(\\*\\*))|(?:(/|%))|(?:(\\+|-))|(?:(<<<|>>>|<<|>>))|(?:(<=|>=|<|>))|(?:(===|==\\?|!==|!=\\?|==|!=))|(?:(&&))|(?:(\\|\\|))|(?:(&))|(?:(\\^~|\\^|~\\^))|(?:(\\|))|(?:(~&|~\\||!|~))|(?:(::))|(?:(:))|(?:(,))|(?:(\\$))|(?:(\\.\\.))|(?:(\\.))|(?:(=))|(?:(\\#))|(?:(\\{))|(?:(\\[))|(?:(\\())|(?:(\\}))|(?:(\\]))|(?:(\\)))|(?:(;))|(?:(\\*))|(?:(\\balways_comb\\b))|(?:(\\balways_ff\\b))|(?:(\\bassign\\b))|(?:(\\basync_high\\b))|(?:(\\basync_low\\b))|(?:(\\bas\\b))|(?:(\\bbit\\b))|(?:(\\bcase\\b))|(?:(\\bdefault\\b))|(?:(\\belse\\b))|(?:(\\benum\\b))|(?:(\\bexport\\b))|(?:(\\bf32\\b))|(?:(\\bf64\\b))|(?:(\\bfor\\b))|(?:(\\bfunction\\b))|(?:(\\bi32\\b))|(?:(\\bi64\\b))|(?:(\\bif_reset\\b))|(?:(\\bif\\b))|(?:(\\bimport\\b))|(?:(\\binout\\b))|(?:(\\binput\\b))|(?:(\\binst\\b))|(?:(\\binterface\\b))|(?:(\\bin\\b))|(?:(\\blocalparam\\b))|(?:(\\blogic\\b))|(?:(\\bmodport\\b))|(?:(\\bmodule\\b))|(?:(\\bnegedge\\b))|(?:(\\boutput\\b))|(?:(\\bpackage\\b))|(?:(\\bparameter\\b))|(?:(\\bposedge\\b))|(?:(\\bref\\b))|(?:(\\brepeat\\b))|(?:(\\breturn\\b))|(?:(\\bstep\\b))|(?:(\\bstruct\\b))|(?:(\\bsync_high\\b))|(?:(\\bsync_low\\b))|(?:(\\btri\\b))|(?:(\\bu32\\b))|(?:(\\bu64\\b))|(?:(\\bvar\\b))|(?:([a-zA-Z_][0-9a-zA-Z_]*))|(?:(.))",
    bytes
);
regexity::regex!(
    Case15,
    "(?:(?:\"|'|\\]|\\}|\\\\|\\d|(?:nan|infinity|true|false|null|undefined|symbol|math)|`|-|\\+)+[)]*;?((?:\\s|-|~|!|\\{\\}|\\|\\||\\+)*.*(?:.*=.*)))",
    bytes
);
regexity::regex!(Case16, ".*.*=.*", bytes);
regexity::regex!(Case17, ".*.*=.*", bytes);
regexity::regex!(
    Case18,
    "^([A-Z0-9]+);([^;]+);([^;]+);([0-9]+);([^;]+);([^;]*);([0-9]*);([0-9]*);([-0-9/]*);([YN]);([^;]*);([^;]*);([^;]*);([^;]*);([^;]*)$",
    bytes
);
regexity::regex!(Case19, "\\b[0-9A-Za-z_]+\\b", bytes);
regexity::regex!(Case20, "\\b\\w+\\b");
regexity::regex!(Case21, "\\b[0-9A-Za-z_]{12,}\\b", bytes);
regexity::regex!(Case22, "\\b\\w{12,}\\b");
regexity::regex!(
    Case23,
    "(('|\")((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))('|\").*?(\\n^.*?){0,4}(('|\")[a-zA-Z0-9+/]{40}('|\"))+|('|\")[a-zA-Z0-9+/]{40}('|\").*?(\\n^.*?){0,3}('|\")((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))('|\"))+",
    bytes
);
regexity::regex!(Case24, "((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))", bytes);
regexity::regex!(Case25, "[A-Za-z]{8,13}", bytes);
regexity::regex!(Case26, "\\p{L}{8,13}");
regexity::regex!(
    Case27,
    "[A-Za-z]{10}\\s+[\\s\\S]{0,100}Result[\\s\\S]{0,100}\\s+[A-Za-z]{10}",
    bytes
);
regexity::regex!(Case28, "(?:[A-Z][a-z]+\\s*){10,100}", bytes);
regexity::regex!(
    Case29,
    "^([^ ]+ [^ ]+) ([DIWEF])[1234]: ((?:(?:\\[[^\\]]*?\\]|\\([^\\)]*?\\)): )*)(.*?) \\{([^\\}]*)\\}$",
    bytes
);
regexity::regex!(
    Case30,
    "(?:absentmindedness)|(?:absentmindedness's)|(?:abstemiousness's)|(?:abstractedness's)|(?:acceptability's)|(?:acceptableness's)|(?:accessibility's)|(?:acclimatization)|(?:acclimatization's)|(?:accommodatingly)|(?:accommodation's)|(?:accompaniment's)|(?:accomplishment's)|(?:accomplishments)|(?:accountability's)|(?:accouterments's)|(?:accreditation's)|(?:acculturation's)|(?:acetaminophen's)|(?:acknowledgment's)|(?:acknowledgments)|(?:acquaintanceship)|(?:acquaintanceship's)|(?:acquisitiveness)|(?:acquisitiveness's)|(?:acrimoniousness)|(?:acrimoniousness's)|(?:actualization's)|(?:acupuncturist's)|(?:administration's)|(?:administrations)|(?:administratively)|(?:administrator's)|(?:admissibility's)|(?:adventurousness)|(?:adventurousness's)|(?:advertisement's)|(?:aerodynamically)|(?:afforestation's)|(?:agglomeration's)|(?:agglutination's)|(?:aggrandizement's)|(?:aggressiveness's)|(?:agreeableness's)|(?:agriculturalist)|(?:agriculturalist's)|(?:agriculturalists)|(?:agriculturist's)|(?:airworthiness's)|(?:alphabetization)|(?:alphabetization's)|(?:alphabetizations)|(?:alphanumerically)|(?:amateurishness's)|(?:ambassadorship's)|(?:ambassadorships)|(?:ambidexterity's)|(?:ambitiousness's)|(?:Americanization)|(?:Americanization's)|(?:Americanizations)|(?:amniocentesis's)|(?:amorphousness's)|(?:amplification's)|(?:anachronistically)|(?:analogousness's)|(?:Andrianampoinimerina)|(?:Andrianampoinimerina's)|(?:anesthesiologist)|(?:anesthesiologist's)|(?:anesthesiologists)|(?:anesthesiology's)|(?:anesthetization)|(?:anesthetization's)|(?:anesthetizations)|(?:animadversion's)|(?:antagonistically)|(?:anthropocentric)|(?:anthropological)|(?:anthropologically)|(?:anthropologist's)|(?:anthropologists)|(?:anthropomorphic)|(?:anthropomorphically)|(?:anthropomorphism)|(?:anthropomorphism's)|(?:anthropomorphize)|(?:anthropomorphous)|(?:antiabortionist)|(?:antiabortionist's)|(?:antiabortionists)|(?:antibacterial's)|(?:anticlimactically)|(?:anticoagulant's)|(?:anticommunism's)|(?:anticommunist's)|(?:antidepressant's)|(?:antidepressants)|(?:antihistamine's)|(?:antilogarithm's)|(?:antiperspirant's)|(?:antiperspirants)|(?:antiquarianism's)|(?:antispasmodic's)|(?:antivivisectionist)|(?:antivivisectionist's)|(?:antivivisectionists)|(?:applicability's)|(?:apportionment's)|(?:apprehensiveness)|(?:apprehensiveness's)|(?:apprenticeship's)|(?:apprenticeships)|(?:appropriateness)|(?:appropriateness's)|(?:appropriation's)|(?:approximation's)|(?:arbitrariness's)|(?:archaeologically)|(?:archaeologist's)|(?:archbishopric's)|(?:architectonics's)|(?:architecturally)|(?:argumentation's)|(?:argumentatively)|(?:argumentativeness)|(?:argumentativeness's)|(?:aristocratically)|(?:arithmetician's)|(?:aromatherapist's)|(?:aromatherapists)|(?:arteriosclerosis)|(?:arteriosclerosis's)|(?:articulateness's)|(?:artificiality's)|(?:ascertainment's)|(?:assassination's)|(?:assemblywoman's)|(?:assertiveness's)|(?:assiduousness's)|(?:astrophysicist's)|(?:astrophysicists)|(?:atherosclerosis)|(?:atherosclerosis's)|(?:atherosclerotic)|(?:atmospherically)|(?:atrioventricular)|(?:atrociousness's)|(?:attainability's)|(?:attentiveness's)|(?:attractiveness's)|(?:audaciousness's)|(?:auspiciousness's)|(?:Australopithecus)|(?:Australopithecus's)|(?:authentication's)|(?:authentications)|(?:authoritarianism)|(?:authoritarianism's)|(?:authoritarian's)|(?:authoritatively)|(?:authoritativeness)|(?:authoritativeness's)|(?:authorization's)|(?:autobiographer's)|(?:autobiographers)|(?:autobiographical)|(?:autobiographically)|(?:autobiographies)|(?:autobiography's)|(?:baccalaureate's)|(?:backscratching's)|(?:bacteriological)|(?:bacteriologist's)|(?:bacteriologists)|(?:bastardization's)|(?:bastardizations)|(?:beatification's)|(?:beautification's)|(?:bibliographer's)|(?:bibliographical)|(?:bibliographically)|(?:bidirectionally)|(?:bigheartedness's)|(?:biodegradability)|(?:biodegradability's)|(?:biotechnological)|(?:biotechnology's)|(?:bipartisanship's)|(?:blamelessness's)|(?:blameworthiness)|(?:blameworthiness's)|(?:bloodlessness's)|(?:bloodthirstiest)|(?:bloodthirstiness)|(?:bloodthirstiness's)|(?:boardinghouse's)|(?:boisterousness's)|(?:bougainvillea's)|(?:bouillabaisse's)|(?:boundlessness's)|(?:bounteousness's)|(?:bountifulness's)|(?:bowdlerization's)|(?:bowdlerizations)|(?:brainchildren's)|(?:brainstorming's)|(?:breathlessness's)|(?:Brobdingnagian's)|(?:brokenheartedly)|(?:brotherliness's)|(?:brutalization's)|(?:bullheadedness's)|(?:bumptiousness's)|(?:bureaucratically)|(?:bureaucratization)|(?:bureaucratization's)|(?:bureaucratizing)|(?:businessperson's)|(?:businesspersons)|(?:businesswoman's)|(?:Butterfingers's)|(?:butterfingers's)|(?:cabinetmaking's)|(?:calcification's)|(?:calligraphist's)|(?:Camelopardalis's)|(?:campanologist's)|(?:cannibalization)|(?:cannibalization's)|(?:cantankerousness)|(?:cantankerousness's)|(?:capaciousness's)|(?:capitalistically)|(?:capitalization's)|(?:capriciousness's)|(?:Carboniferous's)|(?:carcinogenicity)|(?:carcinogenicity's)|(?:cardiopulmonary)|(?:carnivorousness)|(?:carnivorousness's)|(?:catastrophically)|(?:categorization's)|(?:categorizations)|(?:cauterization's)|(?:ceaselessness's)|(?:censoriousness's)|(?:centralization's)|(?:cerebrovascular)|(?:ceremoniousness)|(?:ceremoniousness's)|(?:certification's)|(?:chancellorship's)|(?:Chancellorsville)|(?:Chancellorsville's)|(?:Chandrasekhar's)|(?:changeability's)|(?:changeableness's)|(?:channelization's)|(?:Chappaquiddick's)|(?:characteristically)|(?:characteristic's)|(?:characteristics)|(?:characterization)|(?:characterization's)|(?:characterizations)|(?:charitableness's)|(?:Charlottetown's)|(?:Chateaubriand's)|(?:Chattahoochee's)|(?:chauvinistically)|(?:cheerlessness's)|(?:chemotherapeutic)|(?:chieftainship's)|(?:childlessness's)|(?:chivalrousness's)|(?:chlorofluorocarbon)|(?:chlorofluorocarbon's)|(?:chlorofluorocarbons)|(?:cholecystectomy)|(?:choreographer's)|(?:choreographically)|(?:Christmastide's)|(?:Christmastime's)|(?:chronologically)|(?:chrysanthemum's)|(?:cinematographer)|(?:cinematographer's)|(?:cinematographers)|(?:cinematographic)|(?:cinematography's)|(?:circuitousness's)|(?:circumference's)|(?:circumferential)|(?:circumlocution's)|(?:circumlocutions)|(?:circumnavigated)|(?:circumnavigates)|(?:circumnavigating)|(?:circumnavigation)|(?:circumnavigation's)|(?:circumnavigations)|(?:circumscription)|(?:circumscription's)|(?:circumscriptions)|(?:circumspection's)|(?:circumstantially)|(?:circumvention's)|(?:clarification's)|(?:classification's)|(?:classifications)|(?:claustrophobia's)|(?:clearinghouse's)|(?:climatologist's)|(?:cliometrician's)|(?:collaborationist)|(?:collaboration's)|(?:collaboratively)|(?:collectivization)|(?:collectivization's)|(?:colloquialism's)|(?:colorblindness's)|(?:colorfastness's)|(?:colorlessness's)|(?:combativeness's)|(?:combustibility's)|(?:comfortableness)|(?:comfortableness's)|(?:commemoration's)|(?:commercialism's)|(?:commercialization)|(?:commercialization's)|(?:commercializing)|(?:commiseration's)|(?:commissionaires)|(?:committeewoman's)|(?:commodification)|(?:communicability)|(?:communicability's)|(?:communication's)|(?:companionship's)|(?:comparability's)|(?:compartmentalization)|(?:compartmentalization's)|(?:compartmentalize)|(?:compartmentalized)|(?:compartmentalizes)|(?:compartmentalizing)|(?:compassionately)|(?:compatibility's)|(?:competitiveness)|(?:competitiveness's)|(?:comprehensibility)|(?:comprehensibility's)|(?:comprehension's)|(?:comprehensively)|(?:comprehensiveness)|(?:comprehensiveness's)|(?:comprehensive's)|(?:compulsiveness's)|(?:computationally)|(?:computerization)|(?:computerization's)|(?:concatenation's)|(?:conceitedness's)|(?:concentration's)|(?:conceptualization)|(?:conceptualization's)|(?:conceptualizations)|(?:conceptualizing)|(?:concertmaster's)|(?:concessionaire's)|(?:concessionaires)|(?:conclusiveness's)|(?:concupiscence's)|(?:condescendingly)|(?:condescension's)|(?:conductibility's)|(?:confabulation's)|(?:confectioneries)|(?:confectionery's)|(?:confederation's)|(?:confidentiality)|(?:confidentiality's)|(?:configuration's)|(?:conflagration's)|(?:confraternities)|(?:confraternity's)|(?:confrontational)|(?:confrontation's)|(?:conglomeration's)|(?:conglomerations)|(?:congratulation's)|(?:congratulations)|(?:congregationalism)|(?:congregationalism's)|(?:Congregationalist)|(?:congregationalist)|(?:Congregationalist's)|(?:Congregationalists)|(?:congregationalist's)|(?:congregationalists)|(?:congressperson's)|(?:congresspersons)|(?:congresswoman's)|(?:conjunctivitis's)|(?:consanguinity's)|(?:conscientiously)|(?:conscientiousness)|(?:conscientiousness's)|(?:consciousnesses)|(?:consciousness's)|(?:consequentially)|(?:conservationism)|(?:conservationism's)|(?:conservationist)|(?:conservationist's)|(?:conservationists)|(?:considerateness)|(?:considerateness's)|(?:consideration's)|(?:consolidation's)|(?:conspicuousness)|(?:conspicuousness's)|(?:conspiratorially)|(?:Constantinople's)|(?:constellation's)|(?:consternation's)|(?:constitutionalism)|(?:constitutionality)|(?:constitutionality's)|(?:constitutionally)|(?:constitutional's)|(?:constitutionals)|(?:constructionist)|(?:constructionist's)|(?:constructionists)|(?:constructiveness)|(?:constructiveness's)|(?:consubstantiation)|(?:consubstantiation's)|(?:contagiousness's)|(?:containerization)|(?:containerization's)|(?:contamination's)|(?:contemplation's)|(?:contemplatively)|(?:contemplative's)|(?:contemporaneity)|(?:contemporaneity's)|(?:contemporaneous)|(?:contemporaneously)|(?:contemptuousness)|(?:contemptuousness's)|(?:contentedness's)|(?:contentiousness)|(?:contentiousness's)|(?:contextualization)|(?:contextualizing)|(?:contortionist's)|(?:contraception's)|(?:contraceptive's)|(?:contradiction's)|(?:contradistinction)|(?:contradistinction's)|(?:contradistinctions)|(?:contraindicated)|(?:contraindicates)|(?:contraindicating)|(?:contraindication)|(?:contraindication's)|(?:contraindications)|(?:contravention's)|(?:controversially)|(?:convalescence's)|(?:conventionality)|(?:conventionality's)|(?:conventionalize)|(?:conventionalized)|(?:conventionalizes)|(?:conventionalizing)|(?:conversationalist)|(?:conversationalist's)|(?:conversationalists)|(?:conversationally)|(?:convertibility's)|(?:cooperativeness)|(?:cooperativeness's)|(?:correspondence's)|(?:correspondences)|(?:correspondent's)|(?:correspondingly)|(?:corroboration's)|(?:corruptibility's)|(?:cosmetologist's)|(?:cosmopolitanism)|(?:cosmopolitanism's)|(?:councilperson's)|(?:counteraction's)|(?:counterargument)|(?:counterarguments)|(?:counterattacked)|(?:counterattacking)|(?:counterattack's)|(?:counterbalanced)|(?:counterbalance's)|(?:counterbalances)|(?:counterbalancing)|(?:counterclaiming)|(?:counterclockwise)|(?:counterculture's)|(?:countercultures)|(?:counterespionage)|(?:counterespionage's)|(?:counterexamples)|(?:counterfeiter's)|(?:counterinsurgencies)|(?:counterinsurgency)|(?:counterinsurgency's)|(?:counterintelligence)|(?:counterintelligence's)|(?:countermeasure's)|(?:countermeasures)|(?:countermelodies)|(?:counteroffensive)|(?:counteroffensive's)|(?:counteroffensives)|(?:counterpetition)|(?:counterpointing)|(?:counterproductive)|(?:counterrevolution)|(?:counterrevolutionaries)|(?:counterrevolutionary)|(?:counterrevolutionary's)|(?:counterrevolution's)|(?:counterrevolutions)|(?:countersignature)|(?:countersignature's)|(?:countersignatures)|(?:counterstroke's)|(?:counterweight's)|(?:courageousness's)|(?:courteousness's)|(?:craftsmanship's)|(?:creditworthiness)|(?:credulousness's)|(?:criminologist's)|(?:cryptographer's)|(?:crystallization)|(?:crystallization's)|(?:crystallographic)|(?:crystallography)|(?:cumbersomeness's)|(?:curvaceousness's)|(?:custodianship's)|(?:customization's)|(?:Czechoslovakian)|(?:Czechoslovakian's)|(?:Czechoslovakians)|(?:Czechoslovakia's)|(?:daguerreotype's)|(?:daguerreotyping)|(?:dastardliness's)|(?:dauntlessness's)|(?:deceitfulness's)|(?:decentralization)|(?:decentralization's)|(?:deceptiveness's)|(?:declassification)|(?:declassification's)|(?:decolonization's)|(?:decommissioning)|(?:decomposition's)|(?:decompression's)|(?:deconstructionism)|(?:deconstructionist)|(?:deconstructionists)|(?:deconstruction's)|(?:deconstructions)|(?:decontaminating)|(?:decontamination)|(?:decontamination's)|(?:decriminalization)|(?:decriminalization's)|(?:decriminalizing)|(?:defectiveness's)|(?:defenestrations)|(?:defenselessness)|(?:defenselessness's)|(?:defensiveness's)|(?:deforestation's)|(?:dehumanization's)|(?:dehydrogenating)|(?:deliberateness's)|(?:deliciousness's)|(?:deliriousness's)|(?:demagnetization)|(?:demagnetization's)|(?:demilitarization)|(?:demilitarization's)|(?:demobilization's)|(?:democratization)|(?:democratization's)|(?:demographically)|(?:demonetization's)|(?:demonstrability)|(?:demonstration's)|(?:demonstratively)|(?:demonstrativeness)|(?:demonstrativeness's)|(?:demonstrative's)|(?:demoralization's)|(?:demystification)|(?:demystification's)|(?:denationalization)|(?:denationalizing)|(?:denitrification)|(?:deodorization's)|(?:departmentalization)|(?:departmentalization's)|(?:departmentalize)|(?:departmentalized)|(?:departmentalizes)|(?:departmentalizing)|(?:dependability's)|(?:depersonalizing)|(?:depolarization's)|(?:depressurization)|(?:dermatologist's)|(?:desalinization's)|(?:descriptiveness)|(?:descriptiveness's)|(?:desegregation's)|(?:desensitization)|(?:desensitization's)|(?:desertification)|(?:desirableness's)|(?:desperateness's)|(?:dessertspoonful)|(?:dessertspoonfuls)|(?:destabilization)|(?:destabilization's)|(?:destructibility)|(?:destructibility's)|(?:destructiveness)|(?:destructiveness's)|(?:deterioration's)|(?:determination's)|(?:detoxification's)|(?:developmentally)|(?:dexterousness's)|(?:diagnostician's)|(?:diagrammatically)|(?:differentiating)|(?:differentiation)|(?:differentiation's)|(?:digestibility's)|(?:disadvantageous)|(?:disadvantageously)|(?:disaffiliation's)|(?:disagreeableness)|(?:disagreeableness's)|(?:disappearance's)|(?:disappointingly)|(?:disappointment's)|(?:disappointments)|(?:disapprobation's)|(?:disarrangement's)|(?:disassociation's)|(?:disciplinarian's)|(?:disciplinarians)|(?:discoloration's)|(?:discombobulated)|(?:discombobulates)|(?:discombobulating)|(?:discombobulation)|(?:discombobulation's)|(?:disconcertingly)|(?:disconnectedness)|(?:disconnectedness's)|(?:disconnection's)|(?:discontentment's)|(?:discontinuance's)|(?:discontinuances)|(?:discontinuation)|(?:discontinuation's)|(?:discontinuations)|(?:discontinuities)|(?:discontinuity's)|(?:discontinuously)|(?:discountenanced)|(?:discountenances)|(?:discountenancing)|(?:discouragement's)|(?:discouragements)|(?:discrimination's)|(?:discriminator's)|(?:discursiveness's)|(?:disembarkation's)|(?:disembodiment's)|(?:disembowelment's)|(?:disenchantment's)|(?:disenfranchised)|(?:disenfranchisement)|(?:disenfranchisement's)|(?:disenfranchises)|(?:disenfranchising)|(?:disengagement's)|(?:disentanglement)|(?:disentanglement's)|(?:disequilibrium's)|(?:disestablishing)|(?:disestablishment)|(?:disestablishment's)|(?:disfigurement's)|(?:disfranchisement)|(?:disfranchisement's)|(?:disgracefulness)|(?:disgracefulness's)|(?:disgruntlement's)|(?:dishearteningly)|(?:disillusionment)|(?:disillusionment's)|(?:disinclination's)|(?:disinformation's)|(?:disinheritance's)|(?:disintegration's)|(?:disinterestedly)|(?:disinterestedness)|(?:disinterestedness's)|(?:disinvestment's)|(?:disjointedness's)|(?:dismantlement's)|(?:dismemberment's)|(?:disorderliness's)|(?:disorganization)|(?:disorganization's)|(?:disorientation's)|(?:disparagement's)|(?:dispassionately)|(?:dispossession's)|(?:disproportional)|(?:disproportionate)|(?:disproportionately)|(?:disproportion's)|(?:disqualification)|(?:disqualification's)|(?:disqualifications)|(?:disrespectfully)|(?:dissatisfaction)|(?:dissatisfaction's)|(?:dissemination's)|(?:dissimilarities)|(?:dissimilarity's)|(?:dissimilitude's)|(?:dissimulation's)|(?:dissoluteness's)|(?:distastefulness)|(?:distastefulness's)|(?:distinctiveness)|(?:distinctiveness's)|(?:distinguishable)|(?:distributorship)|(?:distributorships)|(?:diversification)|(?:diversification's)|(?:diverticulitis's)|(?:Dnepropetrovsk's)|(?:documentation's)|(?:domestication's)|(?:downheartedness)|(?:downheartedness's)|(?:draftsmanship's)|(?:dramatization's)|(?:ecclesiastically)|(?:educationalists)|(?:effectiveness's)|(?:effervescence's)|(?:efflorescence's)|(?:effortlessness's)|(?:egalitarianism's)|(?:egocentricity's)|(?:egregiousness's)|(?:elaborateness's)|(?:electrification)|(?:electrification's)|(?:electrocardiogram)|(?:electrocardiogram's)|(?:electrocardiograms)|(?:electrocardiograph)|(?:electrocardiograph's)|(?:electrocardiographs)|(?:electrocardiography)|(?:electrocardiography's)|(?:electrocution's)|(?:electrodynamics)|(?:electroencephalogram)|(?:electroencephalogram's)|(?:electroencephalograms)|(?:electroencephalograph)|(?:electroencephalographic)|(?:electroencephalograph's)|(?:electroencephalographs)|(?:electroencephalography)|(?:electroencephalography's)|(?:electrologist's)|(?:electromagnetic)|(?:electromagnetically)|(?:electromagnetism)|(?:electromagnetism's)|(?:electromagnet's)|(?:electrostatics's)|(?:elephantiasis's)|(?:embarrassment's)|(?:embellishment's)|(?:emulsification's)|(?:encapsulation's)|(?:encouragement's)|(?:endocrinologist)|(?:endocrinologist's)|(?:endocrinologists)|(?:endocrinology's)|(?:enfranchisement)|(?:enfranchisement's)|(?:enlightenment's)|(?:entertainment's)|(?:enthusiastically)|(?:entrepreneurial)|(?:entrepreneurship)|(?:environmentalism)|(?:environmentalism's)|(?:environmentalist)|(?:environmentalist's)|(?:environmentalists)|(?:environmentally)|(?:epidemiological)|(?:epidemiologist's)|(?:epidemiologists)|(?:epistemological)|(?:equestrianism's)|(?:equivocalness's)|(?:establishment's)|(?:ethnocentrism's)|(?:ethnographically)|(?:euphemistically)|(?:evangelicalism's)|(?:exclusiveness's)|(?:excommunicating)|(?:excommunication)|(?:excommunication's)|(?:excommunications)|(?:excursiveness's)|(?:exemplification)|(?:exemplification's)|(?:exemplifications)|(?:exhaustiveness's)|(?:exhibitionism's)|(?:exhibitionist's)|(?:existentialism's)|(?:existentialist's)|(?:existentialists)|(?:expansiveness's)|(?:expectoration's)|(?:expeditiousness)|(?:expeditiousness's)|(?:expensiveness's)|(?:experimentation)|(?:experimentation's)|(?:explosiveness's)|(?:expostulation's)|(?:expressionism's)|(?:expressionistic)|(?:expressionist's)|(?:expressionlessly)|(?:expressiveness's)|(?:expropriation's)|(?:exquisiteness's)|(?:extemporaneously)|(?:extemporaneousness)|(?:extemporaneousness's)|(?:extemporization)|(?:extemporization's)|(?:extensiveness's)|(?:extermination's)|(?:externalization)|(?:externalization's)|(?:externalizations)|(?:extracurricular)|(?:extraordinarily)|(?:extrapolation's)|(?:extraterrestrial)|(?:extraterrestrial's)|(?:extraterrestrials)|(?:extraterritorial)|(?:extraterritoriality)|(?:extraterritoriality's)|(?:facetiousness's)|(?:faithlessness's)|(?:falsification's)|(?:familiarization)|(?:familiarization's)|(?:farsightedness's)|(?:fastidiousness's)|(?:faultlessness's)|(?:featherbedding's)|(?:featherweight's)|(?:federalization's)|(?:ferociousness's)|(?:fertilization's)|(?:fictionalization)|(?:fictionalization's)|(?:fictionalizations)|(?:Finnbogadottir's)|(?:flibbertigibbet)|(?:flibbertigibbet's)|(?:flibbertigibbets)|(?:flirtatiousness)|(?:flirtatiousness's)|(?:foolhardiness's)|(?:foreknowledge's)|(?:foresightedness)|(?:foresightedness's)|(?:forgetfulness's)|(?:formalization's)|(?:forthrightness's)|(?:fortification's)|(?:fortuitousness's)|(?:fortuneteller's)|(?:fortunetelling's)|(?:fossilization's)|(?:fractiousness's)|(?:fragmentation's)|(?:fraternization's)|(?:frightfulness's)|(?:frivolousness's)|(?:fruitlessness's)|(?:functionalities)|(?:fundamentalism's)|(?:fundamentalist's)|(?:fundamentalists)|(?:galvanization's)|(?:garrulousness's)|(?:gastroenteritis)|(?:gastroenteritis's)|(?:Gastroenterology)|(?:gastrointestinal)|(?:gastronomically)|(?:generalissimo's)|(?:generalization's)|(?:generalizations)|(?:gentrification's)|(?:gerontologist's)|(?:gerrymandering's)|(?:gesticulation's)|(?:Gewurztraminer's)|(?:glamorization's)|(?:globalization's)|(?:glorification's)|(?:gracelessness's)|(?:grandchildren's)|(?:granddaughter's)|(?:grandiloquence's)|(?:grantsmanship's)|(?:gratification's)|(?:gratuitousness's)|(?:gregariousness's)|(?:grotesqueness's)|(?:groundbreaking's)|(?:groundbreakings)|(?:guilelessness's)|(?:hairsplitting's)|(?:halfheartedness)|(?:halfheartedness's)|(?:hallucination's)|(?:hallucinogenic's)|(?:hallucinogenics)|(?:haphazardness's)|(?:hardheadedness's)|(?:hardheartedness)|(?:hardheartedness's)|(?:harmoniousness's)|(?:harmonization's)|(?:harpsichordist's)|(?:harpsichordists)|(?:healthfulness's)|(?:heartlessness's)|(?:heartsickness's)|(?:Hellenization's)|(?:hermaphrodite's)|(?:Hermaphroditus's)|(?:herpetologist's)|(?:heterogeneity's)|(?:heterogeneously)|(?:heterosexuality)|(?:heterosexuality's)|(?:highhandedness's)|(?:hilariousness's)|(?:historiographer)|(?:historiographer's)|(?:historiographers)|(?:historiography's)|(?:homeschooling's)|(?:homogenization's)|(?:homosexuality's)|(?:honorableness's)|(?:horticulturalist)|(?:horticulturalists)|(?:horticulturist's)|(?:horticulturists)|(?:hospitalization)|(?:hospitalization's)|(?:hospitalizations)|(?:hotheadedness's)|(?:housebreaking's)|(?:housecleaning's)|(?:housemistresses)|(?:Huitzilopotchli)|(?:Huitzilopotchli's)|(?:humanitarianism)|(?:humanitarianism's)|(?:humidification's)|(?:humorlessness's)|(?:hundredweight's)|(?:hybridization's)|(?:hydrocephalus's)|(?:hydrodynamics's)|(?:hydroelectrically)|(?:hydroelectricity)|(?:hydroelectricity's)|(?:hydrogenation's)|(?:hyperactivity's)|(?:hypercritically)|(?:hyperglycemia's)|(?:hyperparathyroidism)|(?:hypersensitiveness)|(?:hypersensitiveness's)|(?:hypersensitivities)|(?:hypersensitivity)|(?:hypersensitivity's)|(?:hyperthyroidism)|(?:hyperthyroidism's)|(?:hyperventilated)|(?:hyperventilates)|(?:hyperventilating)|(?:hyperventilation)|(?:hyperventilation's)|(?:hypnotherapists)|(?:hypochondriac's)|(?:hypothyroidism's)|(?:ichthyologist's)|(?:identification's)|(?:identifications)|(?:idiosyncratically)|(?:illustriousness)|(?:illustriousness's)|(?:imitativeness's)|(?:immaculateness's)|(?:immateriality's)|(?:immaterialness's)|(?:immediateness's)|(?:immobilization's)|(?:immunodeficiency)|(?:immunodeficiency's)|(?:immunodeficient)|(?:immunoglobulins)|(?:impassibility's)|(?:impassiveness's)|(?:impeccability's)|(?:impecuniousness)|(?:impecuniousness's)|(?:impenetrability)|(?:impenetrability's)|(?:imperceptibility)|(?:imperceptibility's)|(?:imperfectness's)|(?:imperialistically)|(?:imperiousness's)|(?:impermeability's)|(?:impersonation's)|(?:imperturbability)|(?:imperturbability's)|(?:impetuousness's)|(?:implacability's)|(?:implausibilities)|(?:implausibility's)|(?:implementation's)|(?:implementations)|(?:impossibilities)|(?:impossibility's)|(?:impoverishment's)|(?:impracticability)|(?:impracticality's)|(?:impreciseness's)|(?:impregnability's)|(?:impressibility's)|(?:impressionability)|(?:impressionability's)|(?:impressionism's)|(?:impressionistic)|(?:impressionist's)|(?:impressiveness's)|(?:improbabilities)|(?:improbability's)|(?:improvisational)|(?:improvisation's)|(?:impulsiveness's)|(?:inaccessibility)|(?:inaccessibility's)|(?:inadmissibility)|(?:inadmissibility's)|(?:inadvisability's)|(?:inalienability's)|(?:inanimateness's)|(?:inappropriately)|(?:inappropriateness)|(?:inappropriateness's)|(?:inarticulateness)|(?:inarticulateness's)|(?:inattentiveness)|(?:inattentiveness's)|(?:incandescence's)|(?:incarceration's)|(?:incestuousness's)|(?:inclusiveness's)|(?:incommensurately)|(?:incompatibilities)|(?:incompatibility)|(?:incompatibility's)|(?:incompleteness's)|(?:incomprehensibility)|(?:incomprehensibility's)|(?:incomprehensible)|(?:incomprehensibly)|(?:incomprehension)|(?:incomprehension's)|(?:inconceivability)|(?:inconceivability's)|(?:inconclusiveness)|(?:inconclusiveness's)|(?:incongruousness)|(?:incongruousness's)|(?:inconsequential)|(?:inconsequentially)|(?:inconsiderately)|(?:inconsiderateness)|(?:inconsiderateness's)|(?:inconsideration)|(?:inconsideration's)|(?:inconsistencies)|(?:inconsistency's)|(?:inconspicuously)|(?:inconspicuousness)|(?:inconspicuousness's)|(?:incontestability)|(?:incontestability's)|(?:incontrovertible)|(?:incontrovertibly)|(?:inconvenience's)|(?:inconveniencing)|(?:incorporation's)|(?:incorrectness's)|(?:incorrigibility)|(?:incorrigibility's)|(?:incorruptibility)|(?:incorruptibility's)|(?:incredibility's)|(?:incrementalist's)|(?:incrementalists)|(?:incrimination's)|(?:indecisiveness's)|(?:indefiniteness's)|(?:indemnification)|(?:indemnification's)|(?:indemnifications)|(?:indestructibility)|(?:indestructibility's)|(?:indeterminacy's)|(?:indeterminately)|(?:indiscriminately)|(?:indispensability)|(?:indispensability's)|(?:indispensable's)|(?:indisposition's)|(?:indissolubility)|(?:indistinctness's)|(?:indistinguishable)|(?:indistinguishably)|(?:individualism's)|(?:individualistic)|(?:individualistically)|(?:individualist's)|(?:individuality's)|(?:individualization)|(?:individualization's)|(?:individualizing)|(?:individuation's)|(?:indivisibility's)|(?:indoctrination's)|(?:industrialism's)|(?:industrialist's)|(?:industrialization)|(?:industrialization's)|(?:industrializing)|(?:industriousness)|(?:industriousness's)|(?:ineffectiveness)|(?:ineffectiveness's)|(?:ineligibility's)|(?:inevitability's)|(?:inexpensiveness)|(?:inexpensiveness's)|(?:inextinguishable)|(?:infallibility's)|(?:infectiousness's)|(?:infinitesimally)|(?:infinitesimal's)|(?:inflammability's)|(?:inflexibility's)|(?:inflorescence's)|(?:informativeness)|(?:informativeness's)|(?:infrastructural)|(?:infrastructure's)|(?:infrastructures)|(?:ingeniousness's)|(?:ingenuousness's)|(?:injudiciousness)|(?:injudiciousness's)|(?:innocuousness's)|(?:inoffensiveness)|(?:inoffensiveness's)|(?:inquisitiveness)|(?:inquisitiveness's)|(?:insatiability's)|(?:inscrutability's)|(?:inscrutableness)|(?:inscrutableness's)|(?:insensibility's)|(?:insensitivity's)|(?:inseparability's)|(?:insidiousness's)|(?:insignificance's)|(?:insignificantly)|(?:instantaneously)|(?:institutionalization)|(?:institutionalization's)|(?:institutionalize)|(?:institutionalized)|(?:institutionalizes)|(?:institutionalizing)|(?:institutionally)|(?:instrumentalist)|(?:instrumentalist's)|(?:instrumentalists)|(?:instrumentality)|(?:instrumentality's)|(?:instrumentation)|(?:instrumentation's)|(?:insubordination)|(?:insubordination's)|(?:insubstantially)|(?:insufficiency's)|(?:insurrectionist)|(?:insurrectionist's)|(?:insurrectionists)|(?:intangibility's)|(?:intellectualism)|(?:intellectualism's)|(?:intellectualize)|(?:intellectualized)|(?:intellectualizes)|(?:intellectualizing)|(?:intelligentsia's)|(?:intelligibility)|(?:intelligibility's)|(?:intensification)|(?:intensification's)|(?:intensiveness's)|(?:interchangeability)|(?:interchangeable)|(?:interchangeably)|(?:intercollegiate)|(?:intercommunicate)|(?:intercommunicated)|(?:intercommunicates)|(?:intercommunicating)|(?:intercommunication)|(?:intercommunication's)|(?:interconnecting)|(?:interconnection)|(?:interconnection's)|(?:interconnections)|(?:intercontinental)|(?:interdenominational)|(?:interdepartmental)|(?:interdependence)|(?:interdependence's)|(?:interdependently)|(?:interdisciplinary)|(?:intergovernmental)|(?:intermarriage's)|(?:internalization)|(?:internalization's)|(?:Internationale's)|(?:internationalism)|(?:internationalism's)|(?:internationalist)|(?:internationalist's)|(?:internationalists)|(?:internationalization)|(?:internationalize)|(?:internationalized)|(?:internationalizes)|(?:internationalizing)|(?:internationally)|(?:international's)|(?:interpenetrated)|(?:interpenetrates)|(?:interpenetrating)|(?:interpenetration)|(?:interpolation's)|(?:interposition's)|(?:interpretation's)|(?:interpretations)|(?:interrelation's)|(?:interrelationship)|(?:interrelationship's)|(?:interrelationships)|(?:interrogation's)|(?:interrogatively)|(?:interrogative's)|(?:interrogatories)|(?:interrogatory's)|(?:interscholastic)|(?:interspersion's)|(?:interventionism)|(?:interventionism's)|(?:interventionist)|(?:interventionist's)|(?:interventionists)|(?:intractability's)|(?:intransigence's)|(?:introspection's)|(?:introspectively)|(?:intrusiveness's)|(?:intuitiveness's)|(?:invariability's)|(?:inventiveness's)|(?:investigation's)|(?:invidiousness's)|(?:invincibility's)|(?:inviolability's)|(?:involuntariness)|(?:involuntariness's)|(?:invulnerability)|(?:invulnerability's)|(?:irrationality's)|(?:irreconcilability)|(?:irreconcilability's)|(?:irresoluteness's)|(?:irresponsibility)|(?:irresponsibility's)|(?:italicization's)|(?:jollification's)|(?:judiciousness's)|(?:jurisprudence's)|(?:justification's)|(?:juxtaposition's)|(?:kaffeeklatsches)|(?:kaffeeklatsch's)|(?:kaleidoscopically)|(?:kindergartner's)|(?:kindheartedness)|(?:kindheartedness's)|(?:Knickerbocker's)|(?:knickerbockers's)|(?:laboriousness's)|(?:lackadaisically)|(?:lasciviousness's)|(?:latitudinarian's)|(?:latitudinarians)|(?:laughingstock's)|(?:lecherousness's)|(?:legitimization's)|(?:leisureliness's)|(?:levelheadedness)|(?:levelheadedness's)|(?:lexicographer's)|(?:lexicographical)|(?:liberalization's)|(?:liberalizations)|(?:licentiousness's)|(?:Liebfraumilch's)|(?:Liechtensteiner)|(?:Liechtensteiner's)|(?:Liechtensteiners)|(?:Liechtenstein's)|(?:lightheartedness)|(?:lightheartedness's)|(?:limitlessness's)|(?:lithographically)|(?:litigiousness's)|(?:loathsomeness's)|(?:loquaciousness's)|(?:lucrativeness's)|(?:ludicrousness's)|(?:lugubriousness's)|(?:luxuriousness's)|(?:Machiavellian's)|(?:macroeconomics's)|(?:magnetization's)|(?:magnification's)|(?:magniloquence's)|(?:maintainability)|(?:majoritarianism)|(?:maladjustment's)|(?:maladministration)|(?:maladroitness's)|(?:maliciousness's)|(?:manageability's)|(?:maneuverability)|(?:maneuverability's)|(?:manifestation's)|(?:manufacturing's)|(?:marginalization)|(?:marginalization's)|(?:marketability's)|(?:marriageability)|(?:marriageability's)|(?:masochistically)|(?:Massachusetts's)|(?:materialistically)|(?:materialization)|(?:materialization's)|(?:mathematician's)|(?:matriculation's)|(?:meaningfulness's)|(?:meaninglessness)|(?:meaninglessness's)|(?:mechanistically)|(?:mechanization's)|(?:Mediterranean's)|(?:mellifluousness)|(?:mellifluousness's)|(?:melodiousness's)|(?:melodramatically)|(?:melodramatics's)|(?:Mephistopheles's)|(?:merchandising's)|(?:mercilessness's)|(?:Mercurochrome's)|(?:meretriciousness)|(?:meretriciousness's)|(?:meritoriousness)|(?:meritoriousness's)|(?:Messerschmidt's)|(?:metamorphosis's)|(?:metempsychosis's)|(?:meteorologist's)|(?:methamphetamine)|(?:methamphetamine's)|(?:methodicalness's)|(?:methodologically)|(?:meticulousness's)|(?:microaggression)|(?:microaggression's)|(?:microaggressions)|(?:microbiological)|(?:microbiologist's)|(?:microbiologists)|(?:microcomputer's)|(?:microeconomics's)|(?:microelectronic)|(?:microelectronics)|(?:microelectronics's)|(?:micromanagement)|(?:micromanagement's)|(?:micrometeorite's)|(?:micrometeorites)|(?:microorganism's)|(?:microprocessor's)|(?:microprocessors)|(?:microscopically)|(?:militarization's)|(?:millionairesses)|(?:miniaturization)|(?:miniaturization's)|(?:misanthropically)|(?:misanthropist's)|(?:misapplication's)|(?:misapplications)|(?:misapprehending)|(?:misapprehension)|(?:misapprehension's)|(?:misapprehensions)|(?:misappropriated)|(?:misappropriates)|(?:misappropriating)|(?:misappropriation)|(?:misappropriation's)|(?:misappropriations)|(?:miscalculation's)|(?:miscalculations)|(?:miscegenation's)|(?:miscellaneously)|(?:mischievousness)|(?:mischievousness's)|(?:miscommunication)|(?:miscommunications)|(?:misconception's)|(?:misconstruction)|(?:misconstruction's)|(?:misconstructions)|(?:miserableness's)|(?:misgovernment's)|(?:misinformation's)|(?:misinterpretation)|(?:misinterpretation's)|(?:misinterpretations)|(?:misinterpreting)|(?:mismanagement's)|(?:mispronunciation)|(?:mispronunciation's)|(?:mispronunciations)|(?:misrepresentation)|(?:misrepresentation's)|(?:misrepresentations)|(?:misrepresenting)|(?:Mississippian's)|(?:misunderstanding)|(?:misunderstanding's)|(?:misunderstandings)|(?:modernization's)|(?:Mohammedanism's)|(?:mollification's)|(?:momentariness's)|(?:momentousness's)|(?:monocotyledonous)|(?:monocotyledon's)|(?:mononucleosis's)|(?:monopolization's)|(?:monotonousness's)|(?:monounsaturated)|(?:mortification's)|(?:motionlessness's)|(?:mountaineering's)|(?:Muhammadanism's)|(?:multiculturalism)|(?:multiculturalism's)|(?:multidimensional)|(?:multidisciplinary)|(?:multifariousness)|(?:multifariousness's)|(?:multilingualism)|(?:multilingualism's)|(?:multimillionaire)|(?:multimillionaire's)|(?:multimillionaires)|(?:multinational's)|(?:multiplication's)|(?:multiplications)|(?:multiprocessing)|(?:multiprocessor's)|(?:multiprocessors)|(?:mummification's)|(?:mysteriousness's)|(?:mystification's)|(?:nanotechnologies)|(?:nanotechnology's)|(?:narcotization's)|(?:nationalistically)|(?:nationalization)|(?:nationalization's)|(?:nationalizations)|(?:naturalization's)|(?:nearsightedness)|(?:nearsightedness's)|(?:Nebuchadnezzar's)|(?:nefariousness's)|(?:neglectfulness's)|(?:negotiability's)|(?:neighborliness's)|(?:neoclassicism's)|(?:neocolonialism's)|(?:neocolonialist's)|(?:neocolonialists)|(?:neoconservative)|(?:neoconservative's)|(?:neoconservatives)|(?:nervelessness's)|(?:Netzahualcoyotl)|(?:Netzahualcoyotl's)|(?:neurotransmitter)|(?:neurotransmitter's)|(?:neurotransmitters)|(?:neutralization's)|(?:newspaperwoman's)|(?:newsworthiness's)|(?:niggardliness's)|(?:nitrification's)|(?:nitrocellulose's)|(?:nitroglycerin's)|(?:noiselessness's)|(?:nonacceptance's)|(?:nonadministrative)|(?:nonaggression's)|(?:nonappearance's)|(?:nonattendance's)|(?:nonavailability)|(?:nonavailability's)|(?:nonbelligerent's)|(?:nonbelligerents)|(?:noncommercial's)|(?:noncommunicable)|(?:noncompliance's)|(?:noncomprehending)|(?:nonconformist's)|(?:nonconformity's)|(?:nonconstructive)|(?:noncontributing)|(?:noncontributory)|(?:noncontroversial)|(?:noncooperation's)|(?:nondeductible's)|(?:nondenominational)|(?:nondepartmental)|(?:nondepreciating)|(?:nondisciplinary)|(?:nondisclosure's)|(?:nondiscrimination)|(?:nondiscrimination's)|(?:nondiscriminatory)|(?:nonequivalent's)|(?:nonexchangeable)|(?:nongovernmental)|(?:noninflammatory)|(?:noninflationary)|(?:nonintellectual)|(?:nonintellectual's)|(?:nonintellectuals)|(?:noninterchangeable)|(?:noninterference)|(?:noninterference's)|(?:nonintervention)|(?:nonintervention's)|(?:nonintoxicating)|(?:nonobservance's)|(?:nonoccupational)|(?:nonparticipant's)|(?:nonparticipants)|(?:nonparticipating)|(?:nonperformance's)|(?:nonprescription)|(?:nonprofessional)|(?:nonprofessional's)|(?:nonprofessionals)|(?:nonproliferation)|(?:nonproliferation's)|(?:nonreciprocal's)|(?:nonreciprocating)|(?:nonrecognition's)|(?:nonrepresentational)|(?:nonresistance's)|(?:nonreturnable's)|(?:nonspecialist's)|(?:nonspecializing)|(?:nonsympathizer's)|(?:nontransferable)|(?:normalization's)|(?:noteworthiness's)|(?:notwithstanding)|(?:nullification's)|(?:nutritiousness's)|(?:objectification)|(?:objectiveness's)|(?:obliviousness's)|(?:obnoxiousness's)|(?:obsequiousness's)|(?:obsessiveness's)|(?:obstreperousness)|(?:obstreperousness's)|(?:obstructionism's)|(?:obstructionist's)|(?:obstructionists)|(?:obstructiveness)|(?:obstructiveness's)|(?:obtrusiveness's)|(?:oceanographer's)|(?:offensiveness's)|(?:offhandedness's)|(?:officiousness's)|(?:oleomargarine's)|(?:oligonucleotide)|(?:oligonucleotides)|(?:omnivorousness's)|(?:openhandedness's)|(?:ophthalmologist)|(?:ophthalmologist's)|(?:ophthalmologists)|(?:ophthalmology's)|(?:opportunistically)|(?:oppressiveness's)|(?:orchestration's)|(?:organizationally)|(?:ornamentation's)|(?:ornithologist's)|(?:orthographically)|(?:osteoarthritis's)|(?:outlandishness's)|(?:outspokenness's)|(?:overabundance's)|(?:overcapitalized)|(?:overcapitalizes)|(?:overcapitalizing)|(?:overcompensated)|(?:overcompensates)|(?:overcompensating)|(?:overcompensation)|(?:overcompensation's)|(?:overconfidence's)|(?:overconscientious)|(?:overemphasizing)|(?:overenthusiastic)|(?:overestimation's)|(?:overgeneralized)|(?:overgeneralizes)|(?:overgeneralizing)|(?:overindulgence's)|(?:overpopulation's)|(?:overproduction's)|(?:oversensitiveness)|(?:oversensitiveness's)|(?:oversimplification)|(?:oversimplification's)|(?:oversimplifications)|(?:oversimplifying)|(?:overspecialization)|(?:overspecialization's)|(?:overspecialized)|(?:overspecializes)|(?:overspecializing)|(?:overstatement's)|(?:overstimulating)|(?:oversubscribing)|(?:palatalization's)|(?:paleontologist's)|(?:paleontologists)|(?:parallelogram's)|(?:paraphernalia's)|(?:paraprofessional)|(?:paraprofessional's)|(?:paraprofessionals)|(?:parapsychologist)|(?:parapsychologist's)|(?:parapsychologists)|(?:parapsychology's)|(?:parasympathetic)|(?:parasympathetics)|(?:parenthetically)|(?:parliamentarian)|(?:parliamentarian's)|(?:parliamentarians)|(?:parthenogenesis)|(?:parthenogenesis's)|(?:participation's)|(?:particleboard's)|(?:particularities)|(?:particularity's)|(?:particularization)|(?:particularization's)|(?:particularizing)|(?:passionflower's)|(?:pasteurization's)|(?:paterfamiliases)|(?:paterfamilias's)|(?:pedestrianization)|(?:pedestrianizing)|(?:penetrability's)|(?:Pennsylvanian's)|(?:penuriousness's)|(?:perambulation's)|(?:perceptiveness's)|(?:percussionist's)|(?:peregrination's)|(?:perfectibility's)|(?:perfectionism's)|(?:perfectionist's)|(?:permissiveness's)|(?:perniciousness's)|(?:perpendicularity)|(?:perpendicularity's)|(?:perpendicularly)|(?:perpendicular's)|(?:personification)|(?:personification's)|(?:personifications)|(?:perspicaciously)|(?:persuasiveness's)|(?:pervasiveness's)|(?:pessimistically)|(?:petrochemical's)|(?:phantasmagoria's)|(?:phantasmagorias)|(?:phantasmagorical)|(?:pharmaceutical's)|(?:pharmaceuticals)|(?:pharmaceutics's)|(?:pharmacological)|(?:pharmacologist's)|(?:pharmacologists)|(?:pharmacopoeia's)|(?:phenobarbital's)|(?:phenomenological)|(?:philanthropically)|(?:philanthropist's)|(?:philanthropists)|(?:philosophically)|(?:philosophizer's)|(?:phosphodiesterase)|(?:phosphorescence)|(?:phosphorescence's)|(?:phosphorescently)|(?:phosphorylation)|(?:photoelectrically)|(?:photoengraver's)|(?:photoengraving's)|(?:photoengravings)|(?:photofinishing's)|(?:photographically)|(?:photojournalism)|(?:photojournalism's)|(?:photojournalist)|(?:photojournalist's)|(?:photojournalists)|(?:photosynthesis's)|(?:photosynthesize)|(?:photosynthesized)|(?:photosynthesizes)|(?:photosynthesizing)|(?:phototypesetter)|(?:phototypesetting)|(?:physiologically)|(?:physiotherapist)|(?:physiotherapist's)|(?:physiotherapists)|(?:physiotherapy's)|(?:picturesqueness)|(?:picturesqueness's)|(?:pigheadedness's)|(?:plainclothesman)|(?:plainclothesman's)|(?:plainclothesmen)|(?:plenipotentiaries)|(?:plenipotentiary)|(?:plenipotentiary's)|(?:pluralization's)|(?:pointlessness's)|(?:poliomyelitis's)|(?:politicization's)|(?:polymerization's)|(?:polypropylene's)|(?:polyunsaturated)|(?:polyunsaturates)|(?:ponderousness's)|(?:Pontchartrain's)|(?:popularization's)|(?:pornographically)|(?:possessiveness's)|(?:postconsonantal)|(?:postmodernism's)|(?:postmodernist's)|(?:powerlessness's)|(?:practicability's)|(?:praiseworthiness)|(?:praiseworthiness's)|(?:preadolescence's)|(?:preadolescences)|(?:prearrangement's)|(?:precariousness's)|(?:precipitation's)|(?:precociousness's)|(?:preconception's)|(?:preconditioning)|(?:predestination's)|(?:predetermination)|(?:predetermination's)|(?:predeterminer's)|(?:predictability's)|(?:predisposition's)|(?:predispositions)|(?:prefabrication's)|(?:prehistorically)|(?:prekindergarten)|(?:prekindergarten's)|(?:prekindergartens)|(?:premeditation's)|(?:preoccupation's)|(?:preponderance's)|(?:prepositionally)|(?:prepossession's)|(?:prepubescence's)|(?:preregistration)|(?:preregistration's)|(?:Presbyterianism)|(?:Presbyterianism's)|(?:Presbyterianisms)|(?:preservationist)|(?:preservationist's)|(?:preservationists)|(?:pressurization's)|(?:prestidigitation)|(?:prestidigitation's)|(?:presumptuousness)|(?:presumptuousness's)|(?:presupposition's)|(?:presuppositions)|(?:pretentiousness)|(?:pretentiousness's)|(?:preternaturally)|(?:prevarication's)|(?:primitiveness's)|(?:primogeniture's)|(?:privatization's)|(?:prizefighting's)|(?:problematically)|(?:procrastinating)|(?:procrastination)|(?:procrastination's)|(?:procrastinator's)|(?:procrastinators)|(?:productiveness's)|(?:professionalism)|(?:professionalism's)|(?:professionalization)|(?:professionalize)|(?:professionalized)|(?:professionalizes)|(?:professionalizing)|(?:professorship's)|(?:profitability's)|(?:prognosticating)|(?:prognostication)|(?:prognostication's)|(?:prognostications)|(?:prognosticator's)|(?:prognosticators)|(?:progressiveness)|(?:progressiveness's)|(?:prohibitionist's)|(?:prohibitionists)|(?:projectionist's)|(?:proliferation's)|(?:pronouncement's)|(?:pronunciation's)|(?:proportionality)|(?:proportionately)|(?:proprietorially)|(?:proprietorship's)|(?:protectionism's)|(?:protectionist's)|(?:protectiveness's)|(?:Protestantism's)|(?:provincialism's)|(?:provocativeness)|(?:provocativeness's)|(?:pseudoscience's)|(?:psychedelically)|(?:psychoanalysis's)|(?:psychoanalyst's)|(?:psychoanalytical)|(?:psychoanalytically)|(?:psychoanalyzing)|(?:psychologically)|(?:psychoneurosis's)|(?:psychopathology)|(?:psychopharmacology)|(?:psychotherapies)|(?:psychotherapist)|(?:psychotherapist's)|(?:psychotherapists)|(?:psychotherapy's)|(?:pugnaciousness's)|(?:pulchritudinous)|(?:pulverization's)|(?:punctiliousness)|(?:punctiliousness's)|(?:purposefulness's)|(?:purposelessness)|(?:pusillanimity's)|(?:pusillanimously)|(?:quadrilateral's)|(?:quadruplicate's)|(?:quadruplicating)|(?:quadruplication)|(?:quadruplication's)|(?:qualification's)|(?:quantification's)|(?:quarrelsomeness)|(?:quarrelsomeness's)|(?:quartermaster's)|(?:querulousness's)|(?:questionnaire's)|(?:quintessentially)|(?:radicalization's)|(?:radioactivity's)|(?:radiotelegraph's)|(?:radiotelegraphs)|(?:radiotelegraphy)|(?:radiotelegraphy's)|(?:radiotelephone's)|(?:radiotelephones)|(?:radiotherapist's)|(?:radiotherapists)|(?:rambunctiousness)|(?:rambunctiousness's)|(?:randomization's)|(?:rapaciousness's)|(?:rapprochement's)|(?:ratiocination's)|(?:rationalization)|(?:rationalization's)|(?:rationalizations)|(?:reaffirmation's)|(?:reafforestation)|(?:reapplication's)|(?:reappointment's)|(?:reapportionment)|(?:reapportionment's)|(?:rearrangement's)|(?:reasonableness's)|(?:rebelliousness's)|(?:recalcitrance's)|(?:recalculation's)|(?:recapitalization)|(?:recapitulation's)|(?:recapitulations)|(?:receptiveness's)|(?:reciprocation's)|(?:reclassification)|(?:reclassification's)|(?:recolonization's)|(?:recommencement's)|(?:recommendation's)|(?:recommendations)|(?:recommissioning)|(?:reconciliation's)|(?:reconciliations)|(?:reconfiguration)|(?:reconfirmation's)|(?:reconfirmations)|(?:reconnaissance's)|(?:reconnaissances)|(?:reconsecration's)|(?:reconsideration)|(?:reconsideration's)|(?:reconstitution's)|(?:Reconstruction's)|(?:reconstruction's)|(?:reconstructions)|(?:recontaminating)|(?:recrimination's)|(?:recrudescence's)|(?:recrystallizing)|(?:rectification's)|(?:redevelopment's)|(?:redistribution's)|(?:reduplication's)|(?:reestablishment)|(?:reestablishment's)|(?:reexamination's)|(?:reforestation's)|(?:reformulation's)|(?:refrigeration's)|(?:refurbishment's)|(?:regimentation's)|(?:regularization's)|(?:regurgitation's)|(?:rehabilitation's)|(?:reimbursement's)|(?:reincarnation's)|(?:reincorporating)|(?:reincorporation)|(?:reincorporation's)|(?:reinforcement's)|(?:reinstatement's)|(?:reintegration's)|(?:reinterpretation)|(?:reinterpretation's)|(?:reinterpretations)|(?:reintroduction's)|(?:relentlessness's)|(?:religiousness's)|(?:relinquishment's)|(?:remarkableness's)|(?:remorselessness)|(?:remorselessness's)|(?:renegotiation's)|(?:reorganization's)|(?:reorganizations)|(?:reorientation's)|(?:repetitiousness)|(?:repetitiousness's)|(?:repetitiveness's)|(?:rephotographing)|(?:replenishment's)|(?:reprehensibility)|(?:reprehensibility's)|(?:representational)|(?:representation's)|(?:representations)|(?:representative's)|(?:representatives)|(?:republicanism's)|(?:republication's)|(?:repulsiveness's)|(?:resentfulness's)|(?:resourcefulness)|(?:resourcefulness's)|(?:respectability's)|(?:respectfulness's)|(?:responsibilities)|(?:responsibility's)|(?:responsiveness's)|(?:restrengthening)|(?:restrictiveness)|(?:restrictiveness's)|(?:restructuring's)|(?:resuscitation's)|(?:retentiveness's)|(?:retrogression's)|(?:retrospection's)|(?:retrospectively)|(?:retrospective's)|(?:reunification's)|(?:reverberation's)|(?:revitalization's)|(?:revivification's)|(?:revolutionaries)|(?:revolutionary's)|(?:revolutionist's)|(?:revolutionizing)|(?:ridiculousness's)|(?:righteousness's)|(?:ritualistically)|(?:rollerskating's)|(?:Rumpelstiltskin)|(?:Rumpelstiltskin's)|(?:rutherfordium's)|(?:sacrosanctness's)|(?:sadomasochism's)|(?:sadomasochistic)|(?:sadomasochist's)|(?:salaciousness's)|(?:sanctification's)|(?:sanctimoniously)|(?:sanctimoniousness)|(?:sanctimoniousness's)|(?:scandalmonger's)|(?:scarification's)|(?:schizophrenia's)|(?:schizophrenic's)|(?:schoolchildren's)|(?:schoolmistresses)|(?:schoolmistress's)|(?:schoolteacher's)|(?:Schwarzenegger's)|(?:Scientologist's)|(?:scintillation's)|(?:screenwriting's)|(?:scrupulousness's)|(?:scurrilousness's)|(?:seaworthiness's)|(?:secretaryship's)|(?:secretiveness's)|(?:secularization's)|(?:sedimentation's)|(?:seductiveness's)|(?:segregationist's)|(?:segregationists)|(?:seismographer's)|(?:selenographer's)|(?:semiautomatic's)|(?:semiconductor's)|(?:semiprofessional)|(?:semiprofessional's)|(?:semiprofessionals)|(?:semitransparent)|(?:sensationalism's)|(?:sensationalist's)|(?:sensationalists)|(?:sensationalized)|(?:sensationalizes)|(?:sensationalizing)|(?:senselessness's)|(?:sensitiveness's)|(?:sensitization's)|(?:sentimentalism's)|(?:sentimentalist's)|(?:sentimentalists)|(?:sentimentality's)|(?:sentimentalization)|(?:sentimentalization's)|(?:sentimentalized)|(?:sentimentalizes)|(?:sentimentalizing)|(?:septuagenarian's)|(?:septuagenarians)|(?:sequestration's)|(?:serialization's)|(?:serviceability's)|(?:servomechanism's)|(?:servomechanisms)|(?:sesquicentennial)|(?:sesquicentennial's)|(?:sesquicentennials)|(?:Shakespearean's)|(?:shamelessness's)|(?:shapelessness's)|(?:sharpshooting's)|(?:shiftlessness's)|(?:shortsightedness)|(?:shortsightedness's)|(?:Shostakovitch's)|(?:signalization's)|(?:signification's)|(?:simplification's)|(?:simplifications)|(?:skateboarding's)|(?:slaughterhouse's)|(?:slaughterhouses)|(?:sledgehammering)|(?:sleeplessness's)|(?:socialization's)|(?:socioeconomically)|(?:solemnization's)|(?:solicitousness's)|(?:solidification's)|(?:sophistication's)|(?:sorrowfulness's)|(?:soundproofing's)|(?:Souphanouvong's)|(?:specialization's)|(?:specializations)|(?:specification's)|(?:speechlessness's)|(?:sportsmanship's)|(?:sprightliness's)|(?:squeamishness's)|(?:stabilization's)|(?:standardization)|(?:standardization's)|(?:staphylococcus's)|(?:statelessness's)|(?:statesmanship's)|(?:steadfastness's)|(?:steppingstone's)|(?:sterilization's)|(?:stigmatization's)|(?:straightforward)|(?:straightforwardly)|(?:straightforwardness)|(?:straightforwardness's)|(?:straightforwards)|(?:straitjacketing)|(?:strangulation's)|(?:stratification's)|(?:strenuousness's)|(?:streptococcus's)|(?:strikebreaker's)|(?:stultification's)|(?:subconsciousness)|(?:subconsciousness's)|(?:subcontractor's)|(?:submissiveness's)|(?:subordination's)|(?:subprofessional)|(?:subprofessional's)|(?:subprofessionals)|(?:subsidization's)|(?:substantiation's)|(?:substantiations)|(?:subversiveness's)|(?:suggestibility's)|(?:suggestiveness's)|(?:sumptuousness's)|(?:superabundance's)|(?:superabundances)|(?:superannuation's)|(?:superciliousness)|(?:superciliousness's)|(?:supercomputer's)|(?:superconducting)|(?:superconductive)|(?:superconductivity)|(?:superconductivity's)|(?:superconductor's)|(?:superconductors)|(?:supererogation's)|(?:superficiality's)|(?:superfluousness)|(?:superfluousness's)|(?:superimposition)|(?:superimposition's)|(?:superintendence)|(?:superintendence's)|(?:superintendency)|(?:superintendency's)|(?:superintendent's)|(?:superintendents)|(?:supernumeraries)|(?:supernumerary's)|(?:superposition's)|(?:supersaturating)|(?:supersaturation)|(?:supersaturation's)|(?:superscription's)|(?:superstitiously)|(?:superstructure's)|(?:superstructures)|(?:supplementation)|(?:supplementation's)|(?:surrealistically)|(?:surreptitiously)|(?:surreptitiousness)|(?:surreptitiousness's)|(?:susceptibilities)|(?:susceptibility's)|(?:swashbuckling's)|(?:swordsmanship's)|(?:syllabication's)|(?:syllabification)|(?:syllabification's)|(?:symbolization's)|(?:sympathetically)|(?:symptomatically)|(?:synchronization)|(?:synchronization's)|(?:synchronizations)|(?:systematization)|(?:systematization's)|(?:tablespoonful's)|(?:talkativeness's)|(?:tantalization's)|(?:tastelessness's)|(?:tatterdemalion's)|(?:tatterdemalions)|(?:technologically)|(?:telecommunication)|(?:telecommunication's)|(?:telecommunications)|(?:telecommunications's)|(?:telecommuting's)|(?:teleconferenced)|(?:teleconference's)|(?:teleconferences)|(?:teleconferencing)|(?:teleconferencing's)|(?:telegraphically)|(?:telemarketing's)|(?:telephotography)|(?:telephotography's)|(?:teleprocessing's)|(?:teletypewriter's)|(?:teletypewriters)|(?:televangelism's)|(?:televangelist's)|(?:temperamentally)|(?:temperateness's)|(?:tempestuousness)|(?:tempestuousness's)|(?:temporariness's)|(?:tenaciousness's)|(?:tendentiousness)|(?:tendentiousness's)|(?:tenderheartedness)|(?:tenderheartedness's)|(?:tentativeness's)|(?:tercentennial's)|(?:terminologically)|(?:thanklessness's)|(?:theatricality's)|(?:therapeutically)|(?:thermodynamics's)|(?:thermoplastic's)|(?:thermostatically)|(?:thoughtfulness's)|(?:thoughtlessness)|(?:thoughtlessness's)|(?:thundershower's)|(?:tintinnabulation)|(?:tintinnabulation's)|(?:tintinnabulations)|(?:toastmistresses)|(?:toastmistress's)|(?:tonsillectomies)|(?:tonsillectomy's)|(?:topographically)|(?:tortoiseshell's)|(?:totalitarianism)|(?:totalitarianism's)|(?:traditionalism's)|(?:traditionalist's)|(?:traditionalists)|(?:Transcaucasia's)|(?:transcendence's)|(?:transcendentalism)|(?:transcendentalism's)|(?:transcendentalist)|(?:transcendentalist's)|(?:transcendentalists)|(?:transcendentally)|(?:transcontinental)|(?:transcription's)|(?:transfiguration)|(?:transfiguration's)|(?:transformation's)|(?:transformations)|(?:transgression's)|(?:transistorizing)|(?:transitiveness's)|(?:transliterating)|(?:transliteration)|(?:transliteration's)|(?:transliterations)|(?:transmigration's)|(?:transmittance's)|(?:transmogrification)|(?:transmogrification's)|(?:transmogrifying)|(?:transmutation's)|(?:transnational's)|(?:transpiration's)|(?:transplantation)|(?:transplantation's)|(?:transportation's)|(?:transposition's)|(?:transsexualism's)|(?:transshipment's)|(?:transubstantiation)|(?:transubstantiation's)|(?:Transylvanian's)|(?:treacherousness)|(?:treacherousness's)|(?:tremulousness's)|(?:triangulation's)|(?:tricentennial's)|(?:trigonometrical)|(?:trinitrotoluene)|(?:trinitrotoluene's)|(?:trivialization's)|(?:troubleshooter's)|(?:troubleshooters)|(?:troubleshooting)|(?:troubleshooting's)|(?:trustworthiness)|(?:trustworthiness's)|(?:typographically)|(?:tyrannosauruses)|(?:tyrannosaurus's)|(?:ultraconservative)|(?:ultraconservative's)|(?:ultraconservatives)|(?:unacceptability)|(?:unaccommodating)|(?:unauthenticated)|(?:unavailability's)|(?:unceremoniously)|(?:uncharacteristic)|(?:uncharacteristically)|(?:uncleanliness's)|(?:uncommunicative)|(?:uncomplainingly)|(?:uncomplimentary)|(?:uncomprehending)|(?:uncomprehendingly)|(?:uncompromisingly)|(?:unconditionally)|(?:unconsciousness)|(?:unconsciousness's)|(?:unconstitutional)|(?:unconstitutionality)|(?:unconstitutionality's)|(?:unconstitutionally)|(?:uncontroversial)|(?:unconventionality)|(?:unconventionality's)|(?:unconventionally)|(?:undemonstrative)|(?:undemonstratively)|(?:underachievement)|(?:underachiever's)|(?:underappreciated)|(?:undercarriage's)|(?:underclassman's)|(?:underclothing's)|(?:underdevelopment)|(?:underdevelopment's)|(?:underemployment)|(?:underemployment's)|(?:underestimate's)|(?:underestimating)|(?:underestimation)|(?:underestimation's)|(?:underestimations)|(?:underexposure's)|(?:undergraduate's)|(?:underhandedness)|(?:underhandedness's)|(?:undernourishment)|(?:undernourishment's)|(?:underprivileged)|(?:underproduction)|(?:underproduction's)|(?:underrepresented)|(?:undersecretaries)|(?:undersecretary's)|(?:understandingly)|(?:understanding's)|(?:understatement's)|(?:understatements)|(?:undervaluation's)|(?:undesirability's)|(?:undifferentiated)|(?:undiscriminating)|(?:undistinguished)|(?:unearthliness's)|(?:unexceptionable)|(?:unexceptionably)|(?:unexceptionally)|(?:unexpectedness's)|(?:unfaithfulness's)|(?:unfamiliarity's)|(?:unflappability's)|(?:unfriendliness's)|(?:ungrammatically)|(?:ungratefulness's)|(?:unhealthiness's)|(?:unimaginatively)|(?:unimplementable)|(?:unintentionally)|(?:uninterruptedly)|(?:uninterruptible)|(?:unmentionable's)|(?:unmentionables's)|(?:unnaturalness's)|(?:unobjectionable)|(?:unobtrusiveness)|(?:unobtrusiveness's)|(?:unpleasantness's)|(?:unprecedentedly)|(?:unpredictability)|(?:unpredictability's)|(?:unpreparedness's)|(?:unprepossessing)|(?:unpretentiously)|(?:unprofessionally)|(?:unpronounceable)|(?:unquestioningly)|(?:unrealistically)|(?:unreasonableness)|(?:unreasonableness's)|(?:unreconstructed)|(?:unreliability's)|(?:unrepresentative)|(?:unresponsiveness)|(?:unresponsiveness's)|(?:unrighteousness)|(?:unrighteousness's)|(?:unsatisfactorily)|(?:unscientifically)|(?:unscrupulousness)|(?:unscrupulousness's)|(?:unselfishness's)|(?:unsightliness's)|(?:unsophisticated)|(?:unsportsmanlike)|(?:unsubstantiated)|(?:unsuitability's)|(?:unsympathetically)|(?:untruthfulness's)|(?:unwholesomeness)|(?:unwholesomeness's)|(?:unwillingness's)|(?:unworldliness's)|(?:upperclassman's)|(?:upperclasswoman)|(?:upperclasswomen)|(?:utilitarianism's)|(?:valedictorian's)|(?:valetudinarianism)|(?:valetudinarianism's)|(?:valetudinarian's)|(?:valetudinarians)|(?:vasoconstriction)|(?:vegetarianism's)|(?:ventriloquism's)|(?:ventriloquist's)|(?:venturesomeness)|(?:venturesomeness's)|(?:venturousness's)|(?:verbalization's)|(?:verisimilitude's)|(?:versification's)|(?:vicariousness's)|(?:victimization's)|(?:videocassette's)|(?:videoconferencing)|(?:vindictiveness's)|(?:violoncellist's)|(?:visualization's)|(?:viticulturist's)|(?:vitrification's)|(?:vivaciousness's)|(?:vivisectionist's)|(?:vivisectionists)|(?:vociferousness's)|(?:voicelessness's)|(?:voluminousness's)|(?:voluptuousness's)|(?:voraciousness's)|(?:vulcanization's)|(?:vulgarization's)|(?:vulnerabilities)|(?:vulnerability's)|(?:Walpurgisnacht's)|(?:warmheartedness)|(?:warmheartedness's)|(?:Washingtonian's)|(?:waterboarding's)|(?:waterproofing's)|(?:weatherboarding)|(?:weatherization's)|(?:weatherperson's)|(?:weatherproofing)|(?:weatherstripped)|(?:weatherstripping)|(?:weatherstripping's)|(?:weightlessness's)|(?:weightlifting's)|(?:westernization's)|(?:whatchamacallit)|(?:whatchamacallit's)|(?:whatchamacallits)|(?:whippersnapper's)|(?:whippersnappers)|(?:wholeheartedness)|(?:wholeheartedness's)|(?:wholesomeness's)|(?:Witwatersrand's)|(?:Wollstonecraft's)|(?:wonderfulness's)|(?:woolgathering's)|(?:Worcestershire's)|(?:worthlessness's)|(?:wrongheadedness)|(?:wrongheadedness's)|(?:Yekaterinburg's)|(?:Yoknapatawpha's)|(?:Zoroastrianism's)|(?:Zoroastrianisms)|(?:Zubenelgenubi's)|(?:Zubeneschamali's)",
    bytes
);
regexity::regex!(
    Case31,
    "(?:(?i)\\b(p8e-[a-z0-9-]{32})(?:[^a-z0-9-]|$))|(?:\\bage1[0-9a-z]{58}\\b)|(?:\\bAGE-SECRET-KEY-1[0-9A-Z]{58}\\b)|(?:(?i)artifactory.{0,50}\\b([a-z0-9]{73})\\b)|(?:\\b((?:A3T[A-Z0-9]|AKIA|AGPA|AIDA|AROA|AIPA|ANPA|ANVA|ASIA)[A-Z0-9]{16})\\b)|(?:(?i)\\baws_?(?:secret)?_?(?:access)?_?(?:key)?[\"'']?\\s{0,30}(?::|=>|=)\\s{0,30}[\"'']?([a-z0-9/+=]{40})\\b)|(?:(?i)aws_?(?:account)_?(?:id)?[\"''`]?\\s{0,30}(?::|=>|=)\\s{0,30}[\"''`]?([0-9]{4}-?[0-9]{4}-?[0-9]{4}))|(?:(?i)(?:aws.?session|aws.?session.?token|aws.?token)[\"''`]?\\s{0,30}(?::|=>|=)\\s{0,30}[\"''`]?([a-z0-9/+=]{16,200})[^a-z0-9/+=])|(?:(?i)amzn\\.mws\\.([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}))|(?:(?i)(?:AccountName|SharedAccessKeyName|SharedSecretIssuer)\\s*=\\s*([^;]{1,80})\\s*;\\s*.{0,10}\\s*(?:AccountKey|SharedAccessKey|SharedSecretValue)\\s*=\\s*([^;]{1,100})(?:;|$))|(?:(https://[a-zA-Z0-9-]+\\.azconfig\\.io);Id=(.{4}-.{2}-.{2}:[a-zA-Z0-9+/]{18,22});Secret=([a-zA-Z0-9+/]{36,50}=))|(?:(?i)codeclima.{0,50}\\b([a-f0-9]{64})\\b)|(?:\\bcio[a-zA-Z0-9]{32}\\b)|(?:(?i)\\b(doo_v1_[a-f0-9]{64})\\b)|(?:(?i)\\b(dop_v1_[a-f0-9]{64})\\b)|(?:(?i)\\b(dor_v1_[a-f0-9]{64})\\b)|(?:\\b(dt0[a-zA-Z]{1}[0-9]{2}\\.[A-Z0-9]{24}\\.[A-Z0-9]{64})\\b)|(?:(?i)\\b(?:facebook|fb).?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{32})\\b)|(?:\\b(EAACEdEose0cBA[a-zA-Z0-9]+)\\b)|(?:(?i)figma.{0,20}\\b([0-9a-f]{4}-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\\b)|(?:(?i)secret.{0,20}\\b([0-9a-z]{32,64})\\b)|(?:(?i)(?:api_key|apikey|access_key|accesskey).{0,3}[ \\t]*(?::|=|:=|=>|,|'|\")[ \\t]*.{0,3}\\b([0-9a-z][0-9a-z\\-._/+]{30,62}[0-9a-z])\\b)|(?:(?:username|USERNAME|user|USER)[ \\t]*=[ \\t]*[\"']([a-zA-Z0-9.@_\\-+]{3,30})[\"']\\s*[,;]?\\s*(?:\\s*(?:\\#|//)[^\\n\\r]*[\\n\\r])*(?:password|pass|PASSWORD|PASS)[ \\t]*=[ \\t]*[\"']([^\"']{5,30})[\"'])|(?:(?:username|USERNAME|user|USER)[ \\t]*=[ \\t]*([a-zA-Z0-9.@_\\-+]{3,30})\\s*;?\\s*(?:\\s*(?:\\#|//)[^\\n\\r]*[\\n\\r])*(?:password|pass|PASSWORD|PASS)[ \\t]*=[ \\t]*(\\S{5,30})(?:\\s|$))|(?:\\b(ghp_[a-zA-Z0-9]{36})\\b)|(?:\\b(gho_[a-zA-Z0-9]{36})\\b)|(?:\\b((?:ghu|ghs)_[a-zA-Z0-9]{36})\\b)|(?:\\b(ghr_[a-zA-Z0-9]{76})\\b)|(?:(?i)(?:github).?(?:api|app|application|client|consumer|customer)?.?(?:id|identifier|key).{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{20})\\b)|(?:(?i)github.?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{40})\\b)|(?:\\b(github_pat_[0-9a-zA-Z_]{82})\\b)|(?:\\b(GR1348941[0-9a-zA-Z_-]{20})(?:\\b|$))|(?:\\b(glpat-[0-9a-zA-Z_-]{20})(?:\\b|$))|(?:\\b(glptt-[0-9a-f]{40})\\b)|(?:(?i)\\b([0-9]+-[a-z0-9_]{32})\\.apps\\.googleusercontent\\.com)|(?:\\b(GOCSPX-[a-zA-Z0-9_-]{28})(?:[^a-zA-Z0-9_-]|$))|(?:(?i)client.?secret.{0,10}\\b([a-z0-9_-]{24})(?:[^a-z0-9_-]|$))|(?:\\b(ya29\\.[0-9A-Za-z_-]{20,1024})(?:[^0-9A-Za-z_-]|$))|(?:\\b(AIza[0-9A-Za-z_-]{35})\\b)|(?:(?i)credentials\\s*\\{(?:\\s*//.*)*\\s*(?:username|password)\\s+['\"]([^'\"]{1,60})['\"](?:\\s*//.*)*\\s*(?:username|password)\\s+['\"]([^'\"]{1,60})['\"])|(?:\\b(eyJrIjoi[A-Za-z0-9]{60,100})\\b)|(?:\\b(glc_eyJrIjoi[A-Za-z0-9]{60,100})\\b)|(?:\\b(glsa_[a-zA-Z0-9]{32}_[a-fA-F0-9]{8})\\b)|(?:(\\$1\\$[./A-Za-z0-9]{8}\\$[./A-Za-z0-9]{22}))|(?:(\\$2[abxy]\\$\\d+\\$[./A-Za-z0-9]{53}))|(?:(?i)heroku.{0,20}key.{0,20}\\b([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\\b)|(?:(?i)jenkins.{0,10}(?:crumb)?.{0,10}\\b([0-9a-f]{32,36})\\b)|(?:\\b(ey[a-zA-Z0-9_-]+\\.ey[a-zA-Z0-9_-]+\\.[a-zA-Z0-9_-]+)(?:[^a-zA-Z0-9_-]|$))|(?:(?i)linkedin.?(?:api|app|application|client|consumer|customer)?.?(?:id|identifier|key).{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{12,14})\\b)|(?:(?i)linkedin.?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{16})\\b)|(?:(?i)(?:mailchimp|mc).{0,20}\\b([a-f0-9]{32}-us[0-9]{1,3})\\b)|(?:(?i)(?:mailgun|mg).{0,20}key-([a-z0-9]{32})\\b)|(?:(?i)(?s)mapbox.{0,30}(pk\\.[a-z0-9\\-+/=]{32,128}\\.[a-z0-9\\-+/=]{20,30})(?:[^a-z0-9\\-+/=]|$))|(?:(?i)(?s)mapbox.{0,30}([st]k\\.[a-z0-9\\-+/=]{32,128}\\.[a-z0-9\\-+/=]{20,30})(?:[^a-z0-9\\-+/=]|$))|(?:(?i)outlook\\.office\\.com/webhook/([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}@[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})/IncomingWebhook/([a-f0-9]{32})/([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}))|(?:(?:(machine\\s+[^\\s]+)|default)\\s+login\\s+([^\\s]+)\\s+password\\s+([^\\s]+))|(?:(?i)\\b([a-z0-9]{6}[a-f0-9]{30}nral)\\b)|(?:(?i)associated with your New Relic account\\.\\s+license_key:\\s*([a-f0-9]{40})\\b)|(?:(?i)\\b(nrak-[a-z0-9]{27})\\b)|(?:(?i)\\b(nraa-[a-f0-9]{27})\\b)|(?:(?i)\\b(nrii-[a-z0-9_-]{32})(?:[^a-z0-9_-]|$))|(?:(?i)\\b(nriq-[a-z0-9_-]{32})(?:[^a-z0-9_-]|$))|(?:(?i)\\b(nrra-[a-f0-9]{42})\\b)|(?:(?i)\\b(px-api-[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})\\b)|(?:(?i)\\b(px-dep-[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})\\b)|(?:\\b(npm_[A-Za-z0-9]{36})\\b)|(?:\\b(oy2[a-z0-9]{43})\\b)|(?:(?i)(?:User|User Id|UserId|Uid)\\s*=\\s*([^\\s;]{3,100})\\s*;[ \\t]*.{0,10}[ \\t]*(?:Password|Pwd)\\s*=\\s*([^\\s;]{3,100})\\s*(?:[;\"']|$))|(?:(?i)(?s)(?:okta|ssws).{0,40}\\b(00[a-z0-9_-]{39})[a-z0-9_]\\b)|(?:\\b(sk-[a-zA-Z0-9]{48})\\b)|(?:-----BEGIN .{0,20} ?PRIVATE KEY ?.{0,20}-----\\s*((?:[a-zA-Z0-9+/=\\s\"',]|\\r|\\n){50,})\\s*-----END .{0,20} ?PRIVATE KEY ?.{0,20}-----)|(?:\\b(PMAK-[a-zA-Z0-9]{24}-[a-zA-Z0-9]{34})\\b)|(?:(?i)psexec.{0,100}-u\\s*(\\S+)\\s+-p\\s*(\\S+))|(?:\\b(pypi-AgEIcHlwaS5vcmc[a-zA-Z0-9_-]{50,})(?:[^a-zA-Z0-9_-]|$))|(?:(?i)\\b(rubygems_[a-f0-9]{48})\\b)|(?:(?i)sauce.{0,50}\\b([a-f0-9-]{36})\\b)|(?:\\b(sgp_[a-zA-Z0-9]{64})\\b)|(?:\\b(SG\\.[0-9A-Za-z_-]{22}\\.[0-9A-Za-z_-]{43})\\b)|(?:\\b((?:[a-zA-Z0-9-]+\\.)*[a-zA-Z0-9-]+\\.myshopify\\.com)\\b)|(?:\\b(shpss_[a-fA-F0-9]{32})\\b)|(?:\\b(shpat_[a-fA-F0-9]{32})\\b)|(?:\\b(shpca_[a-fA-F0-9]{32})\\b)|(?:\\b(shppa_[a-fA-F0-9]{32})\\b)|(?:\\b(xox[baprs]-[a-zA-Z0-9]{10,48})\\b)|(?:\\b(xox[pboa]-[0-9]{12}-[0-9]{12}-[0-9]{12}-[a-z0-9]{32})\\b)|(?:(?i)https://hooks.slack.com/services/(T[a-z0-9_]{8}/B[a-z0-9_]{8,12}/[a-z0-9_]{24}))|(?:(?i)sonar.{0,5}login.{0,5}\\s*\\b([a-f0-9]{40})\\b)|(?:(?i)\\b(sq0atp-[a-z0-9_-]{22})\\b)|(?:(?i)\\b(sq0csp-[a-z0-9_-]{43})\\b)|(?:\\b(hawk\\.[0-9A-Za-z_-]{20}\\.[0-9A-Za-z_-]{20})\\b)|(?:(?i)\\b((?:sk|rk)_live_[a-z0-9]{24})\\b)|(?:(?i)\\b((?:sk|rk)_test_[a-z0-9]{24})\\b)|(?:\\b(\\d+:AA[a-zA-Z0-9_-]{32,33})(?:[^a-zA-Z0-9_-]|$))|(?:(?i)twilio.{0,20}\\b(sk[a-f0-9]{32})\\b)|(?:(?i)\\btwitter.?(?:api|app|application|client|consumer|customer)?.?(?:id|identifier|key).{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{18,25})\\b)|(?:(?i)twitter.?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{35,44})\\b)",
    bytes
);
regexity::regex!(Case32, ".*[^A-Z]|[A-Z]", bytes);
regexity::regex!(Case33, ".*[^A-Z]|[A-Z]", bytes);
regexity::regex!(Case34, ".*[^A-Z]|[A-Z]", bytes);
regexity::regex!(Case35, "\\s[A-Z]{2,4}$", bytes);
regexity::regex!(Case36, "\\s[A-Z]{2,4}$", bytes);
regexity::regex!(Case37, "\\s[A-Z]{2,4}$", bytes);
regexity::regex!(Case38, "([0-9A-F]\\x00){16,32}$", bytes);
regexity::regex!(Case39, "([0-9A-F]\\x00){16,32}$", bytes);
regexity::regex!(Case40, "([0-9A-F]\\x00){16,32}$", bytes);
regexity::regex!(Case41, ".+\\.(yaml|md)$", bytes);
regexity::regex!(Case42, ".+\\.(yaml|md)$", bytes);
regexity::regex!(Case43, ".+\\.(yaml|md)$", bytes);
regexity::regex!(
    Case44,
    "; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\\s{0,5}|\\s{0,5})Build",
    bytes
);

fn ours_0(h: &str) -> usize {
    run_bytes(Model::Count, &Case0, h.as_bytes())
}
#[expect(
    clippy::trivial_regex,
    reason = "the benchmark deliberately measures a literal through regex"
)]
fn theirs_0(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("Sherlock Holmes")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_0(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("Sherlock Holmes")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_0(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("Sherlock Holmes", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_1(h: &str) -> usize {
    run_bytes(Model::Count, &Case1, h.as_bytes())
}
#[expect(
    clippy::trivial_regex,
    reason = "the benchmark deliberately measures a literal through regex"
)]
fn theirs_1(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("Sherlock Holmes")
            .case_insensitive(true)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_1(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(true)
            .build("Sherlock Holmes")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_1(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("Sherlock Holmes", true, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_2(h: &str) -> usize {
    run_str(Model::Count, &Case2, h)
}
#[expect(
    clippy::trivial_regex,
    reason = "the benchmark deliberately measures a literal through regex"
)]
fn theirs_2(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("Шерлок Холмс")
            .case_insensitive(false)
            .unicode(true)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_2(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(false)
            .build("Шерлок Холмс")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_2(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("Шерлок Холмс", false, true)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_3(h: &str) -> usize {
    run_str(Model::Count, &Case3, h)
}
#[expect(
    clippy::trivial_regex,
    reason = "the benchmark deliberately measures a literal through regex"
)]
fn theirs_3(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("Шерлок Холмс")
            .case_insensitive(true)
            .unicode(true)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_3(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(true)
            .build("Шерлок Холмс")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_3(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("Шерлок Холмс", true, true)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_4(h: &str) -> usize {
    run_str(Model::Count, &Case4, h)
}
#[expect(
    clippy::trivial_regex,
    reason = "the reference regex engine is deliberately compared on this literal fixture"
)]
fn theirs_4(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("夏洛克·福尔摩斯")
            .case_insensitive(false)
            .unicode(true)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_4(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(false)
            .build("夏洛克·福尔摩斯")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_4(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("夏洛克·福尔摩斯", false, true)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_5(h: &str) -> usize {
    run_bytes(Model::Count, &Case5, h.as_bytes())
}
fn theirs_5(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(
            "Sherlock Holmes|John Watson|Irene Adler|Inspector Lestrade|Professor Moriarty",
        )
        .case_insensitive(false)
        .unicode(false)
        .size_limit(100 * (1 << 20))
        .dfa_size_limit(100 * (1 << 20))
        .build()
        .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_5(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("Sherlock Holmes|John Watson|Irene Adler|Inspector Lestrade|Professor Moriarty")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_5(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(
            "Sherlock Holmes|John Watson|Irene Adler|Inspector Lestrade|Professor Moriarty",
            false,
            false,
        )
        .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_6(h: &str) -> usize {
    run_bytes(Model::Count, &Case6, h.as_bytes())
}
fn theirs_6(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(
            "Sherlock Holmes|John Watson|Irene Adler|Inspector Lestrade|Professor Moriarty",
        )
        .case_insensitive(true)
        .unicode(false)
        .size_limit(100 * (1 << 20))
        .dfa_size_limit(100 * (1 << 20))
        .build()
        .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_6(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(true)
            .build("Sherlock Holmes|John Watson|Irene Adler|Inspector Lestrade|Professor Moriarty")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_6(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(
            "Sherlock Holmes|John Watson|Irene Adler|Inspector Lestrade|Professor Moriarty",
            true,
            false,
        )
        .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_7(h: &str) -> usize {
    run_str(Model::Count, &Case7, h)
}
fn theirs_7(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(
            "Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти",
        )
        .case_insensitive(false)
        .unicode(true)
        .size_limit(100 * (1 << 20))
        .dfa_size_limit(100 * (1 << 20))
        .build()
        .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_7(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(false)
            .build("Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_7(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(
            "Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти",
            false,
            true,
        )
        .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_8(h: &str) -> usize {
    run_str(Model::Count, &Case8, h)
}
fn theirs_8(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(
            "Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти",
        )
        .case_insensitive(true)
        .unicode(true)
        .size_limit(100 * (1 << 20))
        .dfa_size_limit(100 * (1 << 20))
        .build()
        .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_8(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(true)
            .build("Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_8(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(
            "Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти",
            true,
            true,
        )
        .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_9(h: &str) -> usize {
    run_str(Model::Count, &Case9, h)
}
fn theirs_9(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("夏洛克·福尔摩斯|约翰华生|阿德勒|雷斯垂德|莫里亚蒂教授")
            .case_insensitive(false)
            .unicode(true)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_9(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(false)
            .build("夏洛克·福尔摩斯|约翰华生|阿德勒|雷斯垂德|莫里亚蒂教授")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_9(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(
            "夏洛克·福尔摩斯|约翰华生|阿德勒|雷斯垂德|莫里亚蒂教授",
            false,
            true,
        )
        .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_10(h: &str) -> usize {
    run_bytes(Model::CountSpans, &Case10, h.as_bytes())
}
fn theirs_10(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("((19\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d01[0123]\\d|20\\d\\d01[0123]\\d|19\\d\\d02[0123]\\d|20\\d\\d02[0123]\\d|19\\d\\d03[0123]\\d|20\\d\\d03[0123]\\d|19\\d\\d04[0123]\\d|20\\d\\d04[0123]\\d|19\\d\\d05[0123]\\d|20\\d\\d05[0123]\\d|19\\d\\d06[0123]\\d|20\\d\\d06[0123]\\d|19\\d\\d07[0123]\\d|20\\d\\d07[0123]\\d|19\\d\\d08[0123]\\d|20\\d\\d08[0123]\\d|19\\d\\d09[0123]\\d|20\\d\\d09[0123]\\d|19\\d\\d10[0123]\\d|20\\d\\d10[0123]\\d|19\\d\\d11[0123]\\d|20\\d\\d11[0123]\\d|19\\d\\d12[0123]\\d|20\\d\\d12[0123]\\d|19\\d\\d01|20\\d\\d01|19\\d\\d02|20\\d\\d02|19\\d\\d03|20\\d\\d03|19\\d\\d04|20\\d\\d04|19\\d\\d05|20\\d\\d05|19\\d\\d06|20\\d\\d06|19\\d\\d07|20\\d\\d07|19\\d\\d08|20\\d\\d08|19\\d\\d09|20\\d\\d09|19\\d\\d10|20\\d\\d10|19\\d\\d11|20\\d\\d11|19\\d\\d12|20\\d\\d12|(-?(:[1-9][0-9]*)?[0-9]{4})-(1[0-2]|0[1-9])-(3[01]|0[1-9]|[12][0-9])T(2[0-3]|[01][0-9]):([0-5][0-9]):([0-5][0-9])(?:[.,]+([0-9]+))?((?:Z|[+-](?:2[0-3]|[01][0-9]):[0-5][0-9]))?)|((((\\d{1,2}):(\\d{1,2})(:(\\d{1,2}))?([.,](\\d{1,6}))?\\s*(a.m.|am|p.m.|pm)?\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)?)|((\\d{1,2})\\s*(a.m.|am|p.m.|pm)\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)*))|(19\\d\\d|20\\d\\d)|(first|second|third|fourth|fifth|sixth|seventh|eighth|nineth|tenth)|(\\d+)(st|th|rd|nd)?|(monday|tuesday|wednesday|thursday|friday|saturday|sunday|mandag|tirsdag|onsdag|torsdag|fredag|lordag|sondag|mon|tue|tues|wed|thu|thur|thurs|fri|sat|sun|man|tir|tirs|ons|tor|tors|fre|lor|son)|(january|february|march|april|may|june|july|august|september|october|november|december|enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre|januar|februar|marts|april|maj|juni|juli|august|september|oktober|november|december|jan[.\\s]|ene[.\\s]|feb[.\\s]|mar[.\\s]|apr[.\\s]|abr[.\\s]|may[.\\s]|maj[.\\s]|jun[.\\s]|jul[.\\s]|aug[.\\s]|ago[.\\s]|sep[^A-Za-z]|sept[.\\s]|oct[.\\s]|okt[.\\s]|nov[.\\s]|dec[.\\s]|dic[.\\s])|([/:\\-,.\\s_+@]+)|(next|last)|(due|by|on|during|standard|daylight|savings|time|date|dated|of|to|through|between|until|at|day)){1,1})")
            .case_insensitive(true)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountSpans, re, h.as_bytes())
}
fn pcre2_10(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(true)
            .build("((19\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d01[0123]\\d|20\\d\\d01[0123]\\d|19\\d\\d02[0123]\\d|20\\d\\d02[0123]\\d|19\\d\\d03[0123]\\d|20\\d\\d03[0123]\\d|19\\d\\d04[0123]\\d|20\\d\\d04[0123]\\d|19\\d\\d05[0123]\\d|20\\d\\d05[0123]\\d|19\\d\\d06[0123]\\d|20\\d\\d06[0123]\\d|19\\d\\d07[0123]\\d|20\\d\\d07[0123]\\d|19\\d\\d08[0123]\\d|20\\d\\d08[0123]\\d|19\\d\\d09[0123]\\d|20\\d\\d09[0123]\\d|19\\d\\d10[0123]\\d|20\\d\\d10[0123]\\d|19\\d\\d11[0123]\\d|20\\d\\d11[0123]\\d|19\\d\\d12[0123]\\d|20\\d\\d12[0123]\\d|19\\d\\d01|20\\d\\d01|19\\d\\d02|20\\d\\d02|19\\d\\d03|20\\d\\d03|19\\d\\d04|20\\d\\d04|19\\d\\d05|20\\d\\d05|19\\d\\d06|20\\d\\d06|19\\d\\d07|20\\d\\d07|19\\d\\d08|20\\d\\d08|19\\d\\d09|20\\d\\d09|19\\d\\d10|20\\d\\d10|19\\d\\d11|20\\d\\d11|19\\d\\d12|20\\d\\d12|(-?(:[1-9][0-9]*)?[0-9]{4})-(1[0-2]|0[1-9])-(3[01]|0[1-9]|[12][0-9])T(2[0-3]|[01][0-9]):([0-5][0-9]):([0-5][0-9])(?:[.,]+([0-9]+))?((?:Z|[+-](?:2[0-3]|[01][0-9]):[0-5][0-9]))?)|((((\\d{1,2}):(\\d{1,2})(:(\\d{1,2}))?([.,](\\d{1,6}))?\\s*(a.m.|am|p.m.|pm)?\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)?)|((\\d{1,2})\\s*(a.m.|am|p.m.|pm)\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)*))|(19\\d\\d|20\\d\\d)|(first|second|third|fourth|fifth|sixth|seventh|eighth|nineth|tenth)|(\\d+)(st|th|rd|nd)?|(monday|tuesday|wednesday|thursday|friday|saturday|sunday|mandag|tirsdag|onsdag|torsdag|fredag|lordag|sondag|mon|tue|tues|wed|thu|thur|thurs|fri|sat|sun|man|tir|tirs|ons|tor|tors|fre|lor|son)|(january|february|march|april|may|june|july|august|september|october|november|december|enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre|januar|februar|marts|april|maj|juni|juli|august|september|oktober|november|december|jan[.\\s]|ene[.\\s]|feb[.\\s]|mar[.\\s]|apr[.\\s]|abr[.\\s]|may[.\\s]|maj[.\\s]|jun[.\\s]|jul[.\\s]|aug[.\\s]|ago[.\\s]|sep[^A-Za-z]|sept[.\\s]|oct[.\\s]|okt[.\\s]|nov[.\\s]|dec[.\\s]|dic[.\\s])|([/:\\-,.\\s_+@]+)|(next|last)|(due|by|on|during|standard|daylight|savings|time|date|dated|of|to|through|between|until|at|day)){1,1})")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountSpans, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_10(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("((19\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d01[0123]\\d|20\\d\\d01[0123]\\d|19\\d\\d02[0123]\\d|20\\d\\d02[0123]\\d|19\\d\\d03[0123]\\d|20\\d\\d03[0123]\\d|19\\d\\d04[0123]\\d|20\\d\\d04[0123]\\d|19\\d\\d05[0123]\\d|20\\d\\d05[0123]\\d|19\\d\\d06[0123]\\d|20\\d\\d06[0123]\\d|19\\d\\d07[0123]\\d|20\\d\\d07[0123]\\d|19\\d\\d08[0123]\\d|20\\d\\d08[0123]\\d|19\\d\\d09[0123]\\d|20\\d\\d09[0123]\\d|19\\d\\d10[0123]\\d|20\\d\\d10[0123]\\d|19\\d\\d11[0123]\\d|20\\d\\d11[0123]\\d|19\\d\\d12[0123]\\d|20\\d\\d12[0123]\\d|19\\d\\d01|20\\d\\d01|19\\d\\d02|20\\d\\d02|19\\d\\d03|20\\d\\d03|19\\d\\d04|20\\d\\d04|19\\d\\d05|20\\d\\d05|19\\d\\d06|20\\d\\d06|19\\d\\d07|20\\d\\d07|19\\d\\d08|20\\d\\d08|19\\d\\d09|20\\d\\d09|19\\d\\d10|20\\d\\d10|19\\d\\d11|20\\d\\d11|19\\d\\d12|20\\d\\d12|(-?(:[1-9][0-9]*)?[0-9]{4})-(1[0-2]|0[1-9])-(3[01]|0[1-9]|[12][0-9])T(2[0-3]|[01][0-9]):([0-5][0-9]):([0-5][0-9])(?:[.,]+([0-9]+))?((?:Z|[+-](?:2[0-3]|[01][0-9]):[0-5][0-9]))?)|((((\\d{1,2}):(\\d{1,2})(:(\\d{1,2}))?([.,](\\d{1,6}))?\\s*(a.m.|am|p.m.|pm)?\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)?)|((\\d{1,2})\\s*(a.m.|am|p.m.|pm)\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)*))|(19\\d\\d|20\\d\\d)|(first|second|third|fourth|fifth|sixth|seventh|eighth|nineth|tenth)|(\\d+)(st|th|rd|nd)?|(monday|tuesday|wednesday|thursday|friday|saturday|sunday|mandag|tirsdag|onsdag|torsdag|fredag|lordag|sondag|mon|tue|tues|wed|thu|thur|thurs|fri|sat|sun|man|tir|tirs|ons|tor|tors|fre|lor|son)|(january|february|march|april|may|june|july|august|september|october|november|december|enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre|januar|februar|marts|april|maj|juni|juli|august|september|oktober|november|december|jan[.\\s]|ene[.\\s]|feb[.\\s]|mar[.\\s]|apr[.\\s]|abr[.\\s]|may[.\\s]|maj[.\\s]|jun[.\\s]|jul[.\\s]|aug[.\\s]|ago[.\\s]|sep[^A-Za-z]|sept[.\\s]|oct[.\\s]|okt[.\\s]|nov[.\\s]|dec[.\\s]|dic[.\\s])|([/:\\-,.\\s_+@]+)|(next|last)|(due|by|on|during|standard|daylight|savings|time|date|dated|of|to|through|between|until|at|day)){1,1})", true, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::CountSpans, re, h)
}
fn ours_11(h: &str) -> usize {
    run_str(Model::CountSpans, &Case11, h)
}
fn theirs_11(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("((19\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d01[0123]\\d|20\\d\\d01[0123]\\d|19\\d\\d02[0123]\\d|20\\d\\d02[0123]\\d|19\\d\\d03[0123]\\d|20\\d\\d03[0123]\\d|19\\d\\d04[0123]\\d|20\\d\\d04[0123]\\d|19\\d\\d05[0123]\\d|20\\d\\d05[0123]\\d|19\\d\\d06[0123]\\d|20\\d\\d06[0123]\\d|19\\d\\d07[0123]\\d|20\\d\\d07[0123]\\d|19\\d\\d08[0123]\\d|20\\d\\d08[0123]\\d|19\\d\\d09[0123]\\d|20\\d\\d09[0123]\\d|19\\d\\d10[0123]\\d|20\\d\\d10[0123]\\d|19\\d\\d11[0123]\\d|20\\d\\d11[0123]\\d|19\\d\\d12[0123]\\d|20\\d\\d12[0123]\\d|19\\d\\d01|20\\d\\d01|19\\d\\d02|20\\d\\d02|19\\d\\d03|20\\d\\d03|19\\d\\d04|20\\d\\d04|19\\d\\d05|20\\d\\d05|19\\d\\d06|20\\d\\d06|19\\d\\d07|20\\d\\d07|19\\d\\d08|20\\d\\d08|19\\d\\d09|20\\d\\d09|19\\d\\d10|20\\d\\d10|19\\d\\d11|20\\d\\d11|19\\d\\d12|20\\d\\d12|(-?(:[1-9][0-9]*)?[0-9]{4})-(1[0-2]|0[1-9])-(3[01]|0[1-9]|[12][0-9])T(2[0-3]|[01][0-9]):([0-5][0-9]):([0-5][0-9])(?:[.,]+([0-9]+))?((?:Z|[+-](?:2[0-3]|[01][0-9]):[0-5][0-9]))?)|((((\\d{1,2}):(\\d{1,2})(:(\\d{1,2}))?([.,](\\d{1,6}))?\\s*(a.m.|am|p.m.|pm)?\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)?)|((\\d{1,2})\\s*(a.m.|am|p.m.|pm)\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)*))|(19\\d\\d|20\\d\\d)|(first|second|third|fourth|fifth|sixth|seventh|eighth|nineth|tenth)|(\\d+)(st|th|rd|nd)?|(monday|tuesday|wednesday|thursday|friday|saturday|sunday|mandag|tirsdag|onsdag|torsdag|fredag|lordag|sondag|mon|tue|tues|wed|thu|thur|thurs|fri|sat|sun|man|tir|tirs|ons|tor|tors|fre|lor|son)|(january|february|march|april|may|june|july|august|september|october|november|december|enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre|januar|februar|marts|april|maj|juni|juli|august|september|oktober|november|december|jan[.\\s]|ene[.\\s]|feb[.\\s]|mar[.\\s]|apr[.\\s]|abr[.\\s]|may[.\\s]|maj[.\\s]|jun[.\\s]|jul[.\\s]|aug[.\\s]|ago[.\\s]|sep[^A-Za-z]|sept[.\\s]|oct[.\\s]|okt[.\\s]|nov[.\\s]|dec[.\\s]|dic[.\\s])|([/:\\-,.\\s_+@]+)|(next|last)|(due|by|on|during|standard|daylight|savings|time|date|dated|of|to|through|between|until|at|day)){1,1})")
            .case_insensitive(true)
            .unicode(true)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountSpans, re, h.as_bytes())
}
fn pcre2_11(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(true)
            .build("((19\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d01[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d02[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d03[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d04[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d05[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d06[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d07[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d08[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d09[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d10[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d11[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|20\\d\\d12[0-3]\\d[0-5]\\d[0-5]\\d[0-5]\\d|19\\d\\d01[0123]\\d|20\\d\\d01[0123]\\d|19\\d\\d02[0123]\\d|20\\d\\d02[0123]\\d|19\\d\\d03[0123]\\d|20\\d\\d03[0123]\\d|19\\d\\d04[0123]\\d|20\\d\\d04[0123]\\d|19\\d\\d05[0123]\\d|20\\d\\d05[0123]\\d|19\\d\\d06[0123]\\d|20\\d\\d06[0123]\\d|19\\d\\d07[0123]\\d|20\\d\\d07[0123]\\d|19\\d\\d08[0123]\\d|20\\d\\d08[0123]\\d|19\\d\\d09[0123]\\d|20\\d\\d09[0123]\\d|19\\d\\d10[0123]\\d|20\\d\\d10[0123]\\d|19\\d\\d11[0123]\\d|20\\d\\d11[0123]\\d|19\\d\\d12[0123]\\d|20\\d\\d12[0123]\\d|19\\d\\d01|20\\d\\d01|19\\d\\d02|20\\d\\d02|19\\d\\d03|20\\d\\d03|19\\d\\d04|20\\d\\d04|19\\d\\d05|20\\d\\d05|19\\d\\d06|20\\d\\d06|19\\d\\d07|20\\d\\d07|19\\d\\d08|20\\d\\d08|19\\d\\d09|20\\d\\d09|19\\d\\d10|20\\d\\d10|19\\d\\d11|20\\d\\d11|19\\d\\d12|20\\d\\d12|(-?(:[1-9][0-9]*)?[0-9]{4})-(1[0-2]|0[1-9])-(3[01]|0[1-9]|[12][0-9])T(2[0-3]|[01][0-9]):([0-5][0-9]):([0-5][0-9])(?:[.,]+([0-9]+))?((?:Z|[+-](?:2[0-3]|[01][0-9]):[0-5][0-9]))?)|((((\\d{1,2}):(\\d{1,2})(:(\\d{1,2}))?([.,](\\d{1,6}))?\\s*(a.m.|am|p.m.|pm)?\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)?)|((\\d{1,2})\\s*(a.m.|am|p.m.|pm)\\s*(ACDT|ACST|ACT|ACWDT|ACWST|ADDT|ADMT|ADT|AEDT|AEST|AFT|AHDT|AHST|AKDT|AKST|AKTST|AKTT|ALMST|ALMT|AMST|AMT|ANAST|ANAT|ANT|APT|AQTST|AQTT|ARST|ART|ASHST|ASHT|AST|AWDT|AWST|AWT|AZOMT|AZOST|AZOT|AZST|AZT|BAKST|BAKT|BDST|BDT|BEAT|BEAUT|BIOT|BMT|BNT|BORT|BOST|BOT|BRST|BRT|BST|BTT|BURT|CANT|CAPT|CAST|CAT|CAWT|CCT|CDDT|CDT|CEDT|CEMT|CEST|CET|CGST|CGT|CHADT|CHAST|CHDT|CHOST|CHOT|CIST|CKHST|CKT|CLST|CLT|CMT|COST|COT|CPT|CST|CUT|CVST|CVT|CWT|CXT|ChST|DACT|DAVT|DDUT|DFT|DMT|DUSST|DUST|EASST|EAST|EAT|ECT|EDDT|EDT|EEDT|EEST|EET|EGST|EGT|EHDT|EMT|EPT|EST|ET|EWT|FET|FFMT|FJST|FJT|FKST|FKT|FMT|FNST|FNT|FORT|FRUST|FRUT|GALT|GAMT|GBGT|GEST|GET|GFT|GHST|GILT|GIT|GMT|GST|GYT|HAA|HAC|HADT|HAE|HAP|HAR|HAST|HAT|HAY|HDT|HKST|HKT|HLV|HMT|HNA|HNC|HNE|HNP|HNR|HNT|HNY|HOVST|HOVT|HST|ICT|IDDT|IDT|IHST|IMT|IOT|IRDT|IRKST|IRKT|IRST|ISST|IST|JAVT|JCST|JDT|JMT|JST|JWST|KART|KDT|KGST|KGT|KIZST|KIZT|KMT|KOST|KRAST|KRAT|KST|KUYST|KUYT|KWAT|LHDT|LHST|LINT|LKT|LMT|LMT|LMT|LMT|LRT|LST|MADMT|MADST|MADT|MAGST|MAGT|MALST|MALT|MART|MAWT|MDDT|MDST|MDT|MEST|MET|MHT|MIST|MIT|MMT|MOST|MOT|MPT|MSD|MSK|MSM|MST|MUST|MUT|MVT|MWT|MYT|NCST|NCT|NDDT|NDT|NEGT|NEST|NET|NFT|NMT|NOVST|NOVT|NPT|NRT|NST|NT|NUT|NWT|NZDT|NZMT|NZST|OMSST|OMST|ORAST|ORAT|PDDT|PDT|PEST|PET|PETST|PETT|PGT|PHOT|PHST|PHT|PKST|PKT|PLMT|PMDT|PMMT|PMST|PMT|PNT|PONT|PPMT|PPT|PST|PT|PWT|PYST|PYT|QMT|QYZST|QYZT|RET|RMT|ROTT|SAKST|SAKT|SAMT|SAST|SBT|SCT|SDMT|SDT|SET|SGT|SHEST|SHET|SJMT|SLT|SMT|SRET|SRT|SST|STAT|SVEST|SVET|SWAT|SYOT|TAHT|TASST|TAST|TBIST|TBIT|TBMT|TFT|THA|TJT|TKT|TLT|TMT|TOST|TOT|TRST|TRT|TSAT|TVT|ULAST|ULAT|URAST|URAT|UTC|UYHST|UYST|UYT|UZST|UZT|VET|VLAST|VLAT|VOLST|VOLT|VOST|VUST|VUT|WARST|WART|WAST|WAT|WDT|WEDT|WEMT|WEST|WET|WFT|WGST|WGT|WIB|WIT|WITA|WMT|WSDT|WSST|WST|WT|XJT|YAKST|YAKT|YAPT|YDDT|YDT|YEKST|YEKST|YEKT|YEKT|YERST|YERT|YPT|YST|YWT|zzz|pacific|eastern|mountain|central)*))|(19\\d\\d|20\\d\\d)|(first|second|third|fourth|fifth|sixth|seventh|eighth|nineth|tenth)|(\\d+)(st|th|rd|nd)?|(monday|tuesday|wednesday|thursday|friday|saturday|sunday|mandag|tirsdag|onsdag|torsdag|fredag|lordag|sondag|mon|tue|tues|wed|thu|thur|thurs|fri|sat|sun|man|tir|tirs|ons|tor|tors|fre|lor|son)|(january|february|march|april|may|june|july|august|september|october|november|december|enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre|januar|februar|marts|april|maj|juni|juli|august|september|oktober|november|december|jan[.\\s]|ene[.\\s]|feb[.\\s]|mar[.\\s]|apr[.\\s]|abr[.\\s]|may[.\\s]|maj[.\\s]|jun[.\\s]|jul[.\\s]|aug[.\\s]|ago[.\\s]|sep[^A-Za-z]|sept[.\\s]|oct[.\\s]|okt[.\\s]|nov[.\\s]|dec[.\\s]|dic[.\\s])|([/:\\-,.\\s_+@]+)|(next|last)|(due|by|on|during|standard|daylight|savings|time|date|dated|of|to|through|between|until|at|day)){1,1})")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountSpans, re, h.as_bytes())
}
fn ours_12(h: &str) -> usize {
    run_bytes(Model::GrepCaptures, &Case12, h.as_bytes())
}
fn theirs_12(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(
            "(\\s*)((?:# [Nn][Oo][Qq][Aa])(?::\\s?(([A-Z]+[0-9]+(?:[,\\s]+)?)+))?)",
        )
        .case_insensitive(false)
        .unicode(false)
        .size_limit(100 * (1 << 20))
        .dfa_size_limit(100 * (1 << 20))
        .build()
        .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::GrepCaptures, re, h.as_bytes())
}
fn pcre2_12(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("(\\s*)((?:# [Nn][Oo][Qq][Aa])(?::\\s?(([A-Z]+[0-9]+(?:[,\\s]+)?)+))?)")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::GrepCaptures, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_12(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(
            "(\\s*)((?:# [Nn][Oo][Qq][Aa])(?::\\s?(([A-Z]+[0-9]+(?:[,\\s]+)?)+))?)",
            false,
            false,
        )
        .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::GrepCaptures, re, h)
}
fn ours_13(h: &str) -> usize {
    run_bytes(Model::GrepCaptures, &Case13, h.as_bytes())
}
fn theirs_13(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(
            "(?:# [Nn][Oo][Qq][Aa])(?::\\s?(([A-Z]+[0-9]+(?:[,\\s]+)?)+))?",
        )
        .case_insensitive(false)
        .unicode(false)
        .size_limit(100 * (1 << 20))
        .dfa_size_limit(100 * (1 << 20))
        .build()
        .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::GrepCaptures, re, h.as_bytes())
}
fn pcre2_13(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("(?:# [Nn][Oo][Qq][Aa])(?::\\s?(([A-Z]+[0-9]+(?:[,\\s]+)?)+))?")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::GrepCaptures, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_13(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(
            "(?:# [Nn][Oo][Qq][Aa])(?::\\s?(([A-Z]+[0-9]+(?:[,\\s]+)?)+))?",
            false,
            false,
        )
        .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::GrepCaptures, re, h)
}
fn ours_14(h: &str) -> usize {
    run_bytes(Model::CountCaptures, &Case14, h.as_bytes())
}
fn theirs_14(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("(?:(\\r\\n|\\r|\\n))|(?:([\\t\\v\\f ]+))|(?:((?:(?:(?://.*(?:\\r\\n|\\r|\\n))|(?:/\\*.*?\\*/))\\s*)+))|(?:([0-9]+(?:_[0-9]+)*\\.[0-9]+(?:_[0-9]+)*[eE][+-]?[0-9]+(?:_[0-9]+)*))|(?:([0-9]+(?:_[0-9]+)*\\.[0-9]+(?:_[0-9]+)*))|(?:([0-9]+(?:_[0-9]+)*'[bodh][0-9a-fA-FxzXZ]+(?:_[0-9a-fA-FxzXZ]+)*))|(?:([0-9]+(?:_[0-9]+)*))|(?:('[01xzXZ]))|(?:(\\-:))|(?:(\\->))|(?:(\\+:))|(?:(\\+=|-=|\\*=|/=|%=|&=|\\|=|\\^=|<<=|>>=|<<<=|>>>=))|(?:(\\*\\*))|(?:(/|%))|(?:(\\+|-))|(?:(<<<|>>>|<<|>>))|(?:(<=|>=|<|>))|(?:(===|==\\?|!==|!=\\?|==|!=))|(?:(&&))|(?:(\\|\\|))|(?:(&))|(?:(\\^~|\\^|~\\^))|(?:(\\|))|(?:(~&|~\\||!|~))|(?:(::))|(?:(:))|(?:(,))|(?:(\\$))|(?:(\\.\\.))|(?:(\\.))|(?:(=))|(?:(\\#))|(?:(\\{))|(?:(\\[))|(?:(\\())|(?:(\\}))|(?:(\\]))|(?:(\\)))|(?:(;))|(?:(\\*))|(?:(\\balways_comb\\b))|(?:(\\balways_ff\\b))|(?:(\\bassign\\b))|(?:(\\basync_high\\b))|(?:(\\basync_low\\b))|(?:(\\bas\\b))|(?:(\\bbit\\b))|(?:(\\bcase\\b))|(?:(\\bdefault\\b))|(?:(\\belse\\b))|(?:(\\benum\\b))|(?:(\\bexport\\b))|(?:(\\bf32\\b))|(?:(\\bf64\\b))|(?:(\\bfor\\b))|(?:(\\bfunction\\b))|(?:(\\bi32\\b))|(?:(\\bi64\\b))|(?:(\\bif_reset\\b))|(?:(\\bif\\b))|(?:(\\bimport\\b))|(?:(\\binout\\b))|(?:(\\binput\\b))|(?:(\\binst\\b))|(?:(\\binterface\\b))|(?:(\\bin\\b))|(?:(\\blocalparam\\b))|(?:(\\blogic\\b))|(?:(\\bmodport\\b))|(?:(\\bmodule\\b))|(?:(\\bnegedge\\b))|(?:(\\boutput\\b))|(?:(\\bpackage\\b))|(?:(\\bparameter\\b))|(?:(\\bposedge\\b))|(?:(\\bref\\b))|(?:(\\brepeat\\b))|(?:(\\breturn\\b))|(?:(\\bstep\\b))|(?:(\\bstruct\\b))|(?:(\\bsync_high\\b))|(?:(\\bsync_low\\b))|(?:(\\btri\\b))|(?:(\\bu32\\b))|(?:(\\bu64\\b))|(?:(\\bvar\\b))|(?:([a-zA-Z_][0-9a-zA-Z_]*))|(?:(.))")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountCaptures, re, h.as_bytes())
}
fn pcre2_14(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("(?:(\\r\\n|\\r|\\n))|(?:([\\t\\v\\f ]+))|(?:((?:(?:(?://.*(?:\\r\\n|\\r|\\n))|(?:/\\*.*?\\*/))\\s*)+))|(?:([0-9]+(?:_[0-9]+)*\\.[0-9]+(?:_[0-9]+)*[eE][+-]?[0-9]+(?:_[0-9]+)*))|(?:([0-9]+(?:_[0-9]+)*\\.[0-9]+(?:_[0-9]+)*))|(?:([0-9]+(?:_[0-9]+)*'[bodh][0-9a-fA-FxzXZ]+(?:_[0-9a-fA-FxzXZ]+)*))|(?:([0-9]+(?:_[0-9]+)*))|(?:('[01xzXZ]))|(?:(\\-:))|(?:(\\->))|(?:(\\+:))|(?:(\\+=|-=|\\*=|/=|%=|&=|\\|=|\\^=|<<=|>>=|<<<=|>>>=))|(?:(\\*\\*))|(?:(/|%))|(?:(\\+|-))|(?:(<<<|>>>|<<|>>))|(?:(<=|>=|<|>))|(?:(===|==\\?|!==|!=\\?|==|!=))|(?:(&&))|(?:(\\|\\|))|(?:(&))|(?:(\\^~|\\^|~\\^))|(?:(\\|))|(?:(~&|~\\||!|~))|(?:(::))|(?:(:))|(?:(,))|(?:(\\$))|(?:(\\.\\.))|(?:(\\.))|(?:(=))|(?:(\\#))|(?:(\\{))|(?:(\\[))|(?:(\\())|(?:(\\}))|(?:(\\]))|(?:(\\)))|(?:(;))|(?:(\\*))|(?:(\\balways_comb\\b))|(?:(\\balways_ff\\b))|(?:(\\bassign\\b))|(?:(\\basync_high\\b))|(?:(\\basync_low\\b))|(?:(\\bas\\b))|(?:(\\bbit\\b))|(?:(\\bcase\\b))|(?:(\\bdefault\\b))|(?:(\\belse\\b))|(?:(\\benum\\b))|(?:(\\bexport\\b))|(?:(\\bf32\\b))|(?:(\\bf64\\b))|(?:(\\bfor\\b))|(?:(\\bfunction\\b))|(?:(\\bi32\\b))|(?:(\\bi64\\b))|(?:(\\bif_reset\\b))|(?:(\\bif\\b))|(?:(\\bimport\\b))|(?:(\\binout\\b))|(?:(\\binput\\b))|(?:(\\binst\\b))|(?:(\\binterface\\b))|(?:(\\bin\\b))|(?:(\\blocalparam\\b))|(?:(\\blogic\\b))|(?:(\\bmodport\\b))|(?:(\\bmodule\\b))|(?:(\\bnegedge\\b))|(?:(\\boutput\\b))|(?:(\\bpackage\\b))|(?:(\\bparameter\\b))|(?:(\\bposedge\\b))|(?:(\\bref\\b))|(?:(\\brepeat\\b))|(?:(\\breturn\\b))|(?:(\\bstep\\b))|(?:(\\bstruct\\b))|(?:(\\bsync_high\\b))|(?:(\\bsync_low\\b))|(?:(\\btri\\b))|(?:(\\bu32\\b))|(?:(\\bu64\\b))|(?:(\\bvar\\b))|(?:([a-zA-Z_][0-9a-zA-Z_]*))|(?:(.))")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountCaptures, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_14(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("(?:(\\r\\n|\\r|\\n))|(?:([\\t\\v\\f ]+))|(?:((?:(?:(?://.*(?:\\r\\n|\\r|\\n))|(?:/\\*.*?\\*/))\\s*)+))|(?:([0-9]+(?:_[0-9]+)*\\.[0-9]+(?:_[0-9]+)*[eE][+-]?[0-9]+(?:_[0-9]+)*))|(?:([0-9]+(?:_[0-9]+)*\\.[0-9]+(?:_[0-9]+)*))|(?:([0-9]+(?:_[0-9]+)*'[bodh][0-9a-fA-FxzXZ]+(?:_[0-9a-fA-FxzXZ]+)*))|(?:([0-9]+(?:_[0-9]+)*))|(?:('[01xzXZ]))|(?:(\\-:))|(?:(\\->))|(?:(\\+:))|(?:(\\+=|-=|\\*=|/=|%=|&=|\\|=|\\^=|<<=|>>=|<<<=|>>>=))|(?:(\\*\\*))|(?:(/|%))|(?:(\\+|-))|(?:(<<<|>>>|<<|>>))|(?:(<=|>=|<|>))|(?:(===|==\\?|!==|!=\\?|==|!=))|(?:(&&))|(?:(\\|\\|))|(?:(&))|(?:(\\^~|\\^|~\\^))|(?:(\\|))|(?:(~&|~\\||!|~))|(?:(::))|(?:(:))|(?:(,))|(?:(\\$))|(?:(\\.\\.))|(?:(\\.))|(?:(=))|(?:(\\#))|(?:(\\{))|(?:(\\[))|(?:(\\())|(?:(\\}))|(?:(\\]))|(?:(\\)))|(?:(;))|(?:(\\*))|(?:(\\balways_comb\\b))|(?:(\\balways_ff\\b))|(?:(\\bassign\\b))|(?:(\\basync_high\\b))|(?:(\\basync_low\\b))|(?:(\\bas\\b))|(?:(\\bbit\\b))|(?:(\\bcase\\b))|(?:(\\bdefault\\b))|(?:(\\belse\\b))|(?:(\\benum\\b))|(?:(\\bexport\\b))|(?:(\\bf32\\b))|(?:(\\bf64\\b))|(?:(\\bfor\\b))|(?:(\\bfunction\\b))|(?:(\\bi32\\b))|(?:(\\bi64\\b))|(?:(\\bif_reset\\b))|(?:(\\bif\\b))|(?:(\\bimport\\b))|(?:(\\binout\\b))|(?:(\\binput\\b))|(?:(\\binst\\b))|(?:(\\binterface\\b))|(?:(\\bin\\b))|(?:(\\blocalparam\\b))|(?:(\\blogic\\b))|(?:(\\bmodport\\b))|(?:(\\bmodule\\b))|(?:(\\bnegedge\\b))|(?:(\\boutput\\b))|(?:(\\bpackage\\b))|(?:(\\bparameter\\b))|(?:(\\bposedge\\b))|(?:(\\bref\\b))|(?:(\\brepeat\\b))|(?:(\\breturn\\b))|(?:(\\bstep\\b))|(?:(\\bstruct\\b))|(?:(\\bsync_high\\b))|(?:(\\bsync_low\\b))|(?:(\\btri\\b))|(?:(\\bu32\\b))|(?:(\\bu64\\b))|(?:(\\bvar\\b))|(?:([a-zA-Z_][0-9a-zA-Z_]*))|(?:(.))", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::CountCaptures, re, h)
}
fn ours_15(h: &str) -> usize {
    run_bytes(Model::CountSpans, &Case15, h.as_bytes())
}
fn theirs_15(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("(?:(?:\"|'|\\]|\\}|\\\\|\\d|(?:nan|infinity|true|false|null|undefined|symbol|math)|`|-|\\+)+[)]*;?((?:\\s|-|~|!|\\{\\}|\\|\\||\\+)*.*(?:.*=.*)))")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountSpans, re, h.as_bytes())
}
fn pcre2_15(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("(?:(?:\"|'|\\]|\\}|\\\\|\\d|(?:nan|infinity|true|false|null|undefined|symbol|math)|`|-|\\+)+[)]*;?((?:\\s|-|~|!|\\{\\}|\\|\\||\\+)*.*(?:.*=.*)))")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountSpans, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_15(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("(?:(?:\"|'|\\]|\\}|\\\\|\\d|(?:nan|infinity|true|false|null|undefined|symbol|math)|`|-|\\+)+[)]*;?((?:\\s|-|~|!|\\{\\}|\\|\\||\\+)*.*(?:.*=.*)))", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::CountSpans, re, h)
}
fn ours_16(h: &str) -> usize {
    run_bytes(Model::CountSpans, &Case16, h.as_bytes())
}
fn theirs_16(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(".*.*=.*")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountSpans, re, h.as_bytes())
}
fn pcre2_16(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build(".*.*=.*")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountSpans, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_16(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(".*.*=.*", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::CountSpans, re, h)
}
fn ours_17(h: &str) -> usize {
    run_bytes(Model::CountSpans, &Case17, h.as_bytes())
}
fn theirs_17(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(".*.*=.*")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountSpans, re, h.as_bytes())
}
fn pcre2_17(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build(".*.*=.*")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountSpans, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_17(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(".*.*=.*", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::CountSpans, re, h)
}
fn ours_18(h: &str) -> usize {
    run_bytes(Model::GrepCaptures, &Case18, h.as_bytes())
}
fn theirs_18(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("^([A-Z0-9]+);([^;]+);([^;]+);([0-9]+);([^;]+);([^;]*);([0-9]*);([0-9]*);([-0-9/]*);([YN]);([^;]*);([^;]*);([^;]*);([^;]*);([^;]*)$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::GrepCaptures, re, h.as_bytes())
}
fn pcre2_18(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("^([A-Z0-9]+);([^;]+);([^;]+);([0-9]+);([^;]+);([^;]*);([0-9]*);([0-9]*);([-0-9/]*);([YN]);([^;]*);([^;]*);([^;]*);([^;]*);([^;]*)$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::GrepCaptures, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_18(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("^([A-Z0-9]+);([^;]+);([^;]+);([0-9]+);([^;]+);([^;]*);([0-9]*);([0-9]*);([-0-9/]*);([YN]);([^;]*);([^;]*);([^;]*);([^;]*);([^;]*)$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::GrepCaptures, re, h)
}
fn ours_19(h: &str) -> usize {
    run_bytes(Model::CountSpans, &Case19, h.as_bytes())
}
fn theirs_19(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("\\b[0-9A-Za-z_]+\\b")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountSpans, re, h.as_bytes())
}
fn pcre2_19(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("\\b[0-9A-Za-z_]+\\b")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountSpans, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_19(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("\\b[0-9A-Za-z_]+\\b", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::CountSpans, re, h)
}
fn ours_20(h: &str) -> usize {
    run_str(Model::CountSpans, &Case20, h)
}
fn theirs_20(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("\\b\\w+\\b")
            .case_insensitive(false)
            .unicode(true)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountSpans, re, h.as_bytes())
}
fn pcre2_20(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(false)
            .build("\\b\\w+\\b")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountSpans, re, h.as_bytes())
}
fn ours_21(h: &str) -> usize {
    run_bytes(Model::CountSpans, &Case21, h.as_bytes())
}
fn theirs_21(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("\\b[0-9A-Za-z_]{12,}\\b")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountSpans, re, h.as_bytes())
}
fn pcre2_21(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("\\b[0-9A-Za-z_]{12,}\\b")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountSpans, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_21(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("\\b[0-9A-Za-z_]{12,}\\b", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::CountSpans, re, h)
}
fn ours_22(h: &str) -> usize {
    run_str(Model::CountSpans, &Case22, h)
}
fn theirs_22(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("\\b\\w{12,}\\b")
            .case_insensitive(false)
            .unicode(true)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::CountSpans, re, h.as_bytes())
}
fn pcre2_22(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(false)
            .build("\\b\\w{12,}\\b")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::CountSpans, re, h.as_bytes())
}
fn ours_23(h: &str) -> usize {
    run_bytes(Model::GrepCaptures, &Case23, h.as_bytes())
}
fn theirs_23(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("(('|\")((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))('|\").*?(\\n^.*?){0,4}(('|\")[a-zA-Z0-9+/]{40}('|\"))+|('|\")[a-zA-Z0-9+/]{40}('|\").*?(\\n^.*?){0,3}('|\")((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))('|\"))+")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::GrepCaptures, re, h.as_bytes())
}
fn pcre2_23(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("(('|\")((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))('|\").*?(\\n^.*?){0,4}(('|\")[a-zA-Z0-9+/]{40}('|\"))+|('|\")[a-zA-Z0-9+/]{40}('|\").*?(\\n^.*?){0,3}('|\")((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))('|\"))+")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::GrepCaptures, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_23(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("(('|\")((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))('|\").*?(\\n^.*?){0,4}(('|\")[a-zA-Z0-9+/]{40}('|\"))+|('|\")[a-zA-Z0-9+/]{40}('|\").*?(\\n^.*?){0,3}('|\")((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))('|\"))+", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::GrepCaptures, re, h)
}
fn ours_24(h: &str) -> usize {
    run_bytes(Model::Grep, &Case24, h.as_bytes())
}
fn theirs_24(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Grep, re, h.as_bytes())
}
fn pcre2_24(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Grep, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_24(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("((?:ASIA|AKIA|AROA|AIDA)([A-Z0-7]{16}))", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Grep, re, h)
}
fn ours_25(h: &str) -> usize {
    run_bytes(Model::Count, &Case25, h.as_bytes())
}
fn theirs_25(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("[A-Za-z]{8,13}")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_25(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("[A-Za-z]{8,13}")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_25(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("[A-Za-z]{8,13}", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_26(h: &str) -> usize {
    run_str(Model::Count, &Case26, h)
}
fn theirs_26(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("\\p{L}{8,13}")
            .case_insensitive(false)
            .unicode(true)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_26(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(true)
            .ucp(true)
            .caseless(false)
            .build("\\p{L}{8,13}")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_26(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("\\p{L}{8,13}", false, true)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_27(h: &str) -> usize {
    run_bytes(Model::Count, &Case27, h.as_bytes())
}
fn theirs_27(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(
            "[A-Za-z]{10}\\s+[\\s\\S]{0,100}Result[\\s\\S]{0,100}\\s+[A-Za-z]{10}",
        )
        .case_insensitive(false)
        .unicode(false)
        .size_limit(100 * (1 << 20))
        .dfa_size_limit(100 * (1 << 20))
        .build()
        .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_27(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("[A-Za-z]{10}\\s+[\\s\\S]{0,100}Result[\\s\\S]{0,100}\\s+[A-Za-z]{10}")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_27(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(
            "[A-Za-z]{10}\\s+[\\s\\S]{0,100}Result[\\s\\S]{0,100}\\s+[A-Za-z]{10}",
            false,
            false,
        )
        .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_28(h: &str) -> usize {
    run_bytes(Model::Count, &Case28, h.as_bytes())
}
fn theirs_28(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("(?:[A-Z][a-z]+\\s*){10,100}")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_28(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("(?:[A-Z][a-z]+\\s*){10,100}")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_28(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("(?:[A-Z][a-z]+\\s*){10,100}", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_29(h: &str) -> usize {
    run_bytes(Model::GrepCaptures, &Case29, h.as_bytes())
}
fn theirs_29(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("^([^ ]+ [^ ]+) ([DIWEF])[1234]: ((?:(?:\\[[^\\]]*?\\]|\\([^\\)]*?\\)): )*)(.*?) \\{([^\\}]*)\\}$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::GrepCaptures, re, h.as_bytes())
}
fn pcre2_29(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("^([^ ]+ [^ ]+) ([DIWEF])[1234]: ((?:(?:\\[[^\\]]*?\\]|\\([^\\)]*?\\)): )*)(.*?) \\{([^\\}]*)\\}$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::GrepCaptures, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_29(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("^([^ ]+ [^ ]+) ([DIWEF])[1234]: ((?:(?:\\[[^\\]]*?\\]|\\([^\\)]*?\\)): )*)(.*?) \\{([^\\}]*)\\}$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::GrepCaptures, re, h)
}
fn ours_30(h: &str) -> usize {
    run_bytes(Model::Count, &Case30, h.as_bytes())
}
fn theirs_30(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("(?:absentmindedness)|(?:absentmindedness's)|(?:abstemiousness's)|(?:abstractedness's)|(?:acceptability's)|(?:acceptableness's)|(?:accessibility's)|(?:acclimatization)|(?:acclimatization's)|(?:accommodatingly)|(?:accommodation's)|(?:accompaniment's)|(?:accomplishment's)|(?:accomplishments)|(?:accountability's)|(?:accouterments's)|(?:accreditation's)|(?:acculturation's)|(?:acetaminophen's)|(?:acknowledgment's)|(?:acknowledgments)|(?:acquaintanceship)|(?:acquaintanceship's)|(?:acquisitiveness)|(?:acquisitiveness's)|(?:acrimoniousness)|(?:acrimoniousness's)|(?:actualization's)|(?:acupuncturist's)|(?:administration's)|(?:administrations)|(?:administratively)|(?:administrator's)|(?:admissibility's)|(?:adventurousness)|(?:adventurousness's)|(?:advertisement's)|(?:aerodynamically)|(?:afforestation's)|(?:agglomeration's)|(?:agglutination's)|(?:aggrandizement's)|(?:aggressiveness's)|(?:agreeableness's)|(?:agriculturalist)|(?:agriculturalist's)|(?:agriculturalists)|(?:agriculturist's)|(?:airworthiness's)|(?:alphabetization)|(?:alphabetization's)|(?:alphabetizations)|(?:alphanumerically)|(?:amateurishness's)|(?:ambassadorship's)|(?:ambassadorships)|(?:ambidexterity's)|(?:ambitiousness's)|(?:Americanization)|(?:Americanization's)|(?:Americanizations)|(?:amniocentesis's)|(?:amorphousness's)|(?:amplification's)|(?:anachronistically)|(?:analogousness's)|(?:Andrianampoinimerina)|(?:Andrianampoinimerina's)|(?:anesthesiologist)|(?:anesthesiologist's)|(?:anesthesiologists)|(?:anesthesiology's)|(?:anesthetization)|(?:anesthetization's)|(?:anesthetizations)|(?:animadversion's)|(?:antagonistically)|(?:anthropocentric)|(?:anthropological)|(?:anthropologically)|(?:anthropologist's)|(?:anthropologists)|(?:anthropomorphic)|(?:anthropomorphically)|(?:anthropomorphism)|(?:anthropomorphism's)|(?:anthropomorphize)|(?:anthropomorphous)|(?:antiabortionist)|(?:antiabortionist's)|(?:antiabortionists)|(?:antibacterial's)|(?:anticlimactically)|(?:anticoagulant's)|(?:anticommunism's)|(?:anticommunist's)|(?:antidepressant's)|(?:antidepressants)|(?:antihistamine's)|(?:antilogarithm's)|(?:antiperspirant's)|(?:antiperspirants)|(?:antiquarianism's)|(?:antispasmodic's)|(?:antivivisectionist)|(?:antivivisectionist's)|(?:antivivisectionists)|(?:applicability's)|(?:apportionment's)|(?:apprehensiveness)|(?:apprehensiveness's)|(?:apprenticeship's)|(?:apprenticeships)|(?:appropriateness)|(?:appropriateness's)|(?:appropriation's)|(?:approximation's)|(?:arbitrariness's)|(?:archaeologically)|(?:archaeologist's)|(?:archbishopric's)|(?:architectonics's)|(?:architecturally)|(?:argumentation's)|(?:argumentatively)|(?:argumentativeness)|(?:argumentativeness's)|(?:aristocratically)|(?:arithmetician's)|(?:aromatherapist's)|(?:aromatherapists)|(?:arteriosclerosis)|(?:arteriosclerosis's)|(?:articulateness's)|(?:artificiality's)|(?:ascertainment's)|(?:assassination's)|(?:assemblywoman's)|(?:assertiveness's)|(?:assiduousness's)|(?:astrophysicist's)|(?:astrophysicists)|(?:atherosclerosis)|(?:atherosclerosis's)|(?:atherosclerotic)|(?:atmospherically)|(?:atrioventricular)|(?:atrociousness's)|(?:attainability's)|(?:attentiveness's)|(?:attractiveness's)|(?:audaciousness's)|(?:auspiciousness's)|(?:Australopithecus)|(?:Australopithecus's)|(?:authentication's)|(?:authentications)|(?:authoritarianism)|(?:authoritarianism's)|(?:authoritarian's)|(?:authoritatively)|(?:authoritativeness)|(?:authoritativeness's)|(?:authorization's)|(?:autobiographer's)|(?:autobiographers)|(?:autobiographical)|(?:autobiographically)|(?:autobiographies)|(?:autobiography's)|(?:baccalaureate's)|(?:backscratching's)|(?:bacteriological)|(?:bacteriologist's)|(?:bacteriologists)|(?:bastardization's)|(?:bastardizations)|(?:beatification's)|(?:beautification's)|(?:bibliographer's)|(?:bibliographical)|(?:bibliographically)|(?:bidirectionally)|(?:bigheartedness's)|(?:biodegradability)|(?:biodegradability's)|(?:biotechnological)|(?:biotechnology's)|(?:bipartisanship's)|(?:blamelessness's)|(?:blameworthiness)|(?:blameworthiness's)|(?:bloodlessness's)|(?:bloodthirstiest)|(?:bloodthirstiness)|(?:bloodthirstiness's)|(?:boardinghouse's)|(?:boisterousness's)|(?:bougainvillea's)|(?:bouillabaisse's)|(?:boundlessness's)|(?:bounteousness's)|(?:bountifulness's)|(?:bowdlerization's)|(?:bowdlerizations)|(?:brainchildren's)|(?:brainstorming's)|(?:breathlessness's)|(?:Brobdingnagian's)|(?:brokenheartedly)|(?:brotherliness's)|(?:brutalization's)|(?:bullheadedness's)|(?:bumptiousness's)|(?:bureaucratically)|(?:bureaucratization)|(?:bureaucratization's)|(?:bureaucratizing)|(?:businessperson's)|(?:businesspersons)|(?:businesswoman's)|(?:Butterfingers's)|(?:butterfingers's)|(?:cabinetmaking's)|(?:calcification's)|(?:calligraphist's)|(?:Camelopardalis's)|(?:campanologist's)|(?:cannibalization)|(?:cannibalization's)|(?:cantankerousness)|(?:cantankerousness's)|(?:capaciousness's)|(?:capitalistically)|(?:capitalization's)|(?:capriciousness's)|(?:Carboniferous's)|(?:carcinogenicity)|(?:carcinogenicity's)|(?:cardiopulmonary)|(?:carnivorousness)|(?:carnivorousness's)|(?:catastrophically)|(?:categorization's)|(?:categorizations)|(?:cauterization's)|(?:ceaselessness's)|(?:censoriousness's)|(?:centralization's)|(?:cerebrovascular)|(?:ceremoniousness)|(?:ceremoniousness's)|(?:certification's)|(?:chancellorship's)|(?:Chancellorsville)|(?:Chancellorsville's)|(?:Chandrasekhar's)|(?:changeability's)|(?:changeableness's)|(?:channelization's)|(?:Chappaquiddick's)|(?:characteristically)|(?:characteristic's)|(?:characteristics)|(?:characterization)|(?:characterization's)|(?:characterizations)|(?:charitableness's)|(?:Charlottetown's)|(?:Chateaubriand's)|(?:Chattahoochee's)|(?:chauvinistically)|(?:cheerlessness's)|(?:chemotherapeutic)|(?:chieftainship's)|(?:childlessness's)|(?:chivalrousness's)|(?:chlorofluorocarbon)|(?:chlorofluorocarbon's)|(?:chlorofluorocarbons)|(?:cholecystectomy)|(?:choreographer's)|(?:choreographically)|(?:Christmastide's)|(?:Christmastime's)|(?:chronologically)|(?:chrysanthemum's)|(?:cinematographer)|(?:cinematographer's)|(?:cinematographers)|(?:cinematographic)|(?:cinematography's)|(?:circuitousness's)|(?:circumference's)|(?:circumferential)|(?:circumlocution's)|(?:circumlocutions)|(?:circumnavigated)|(?:circumnavigates)|(?:circumnavigating)|(?:circumnavigation)|(?:circumnavigation's)|(?:circumnavigations)|(?:circumscription)|(?:circumscription's)|(?:circumscriptions)|(?:circumspection's)|(?:circumstantially)|(?:circumvention's)|(?:clarification's)|(?:classification's)|(?:classifications)|(?:claustrophobia's)|(?:clearinghouse's)|(?:climatologist's)|(?:cliometrician's)|(?:collaborationist)|(?:collaboration's)|(?:collaboratively)|(?:collectivization)|(?:collectivization's)|(?:colloquialism's)|(?:colorblindness's)|(?:colorfastness's)|(?:colorlessness's)|(?:combativeness's)|(?:combustibility's)|(?:comfortableness)|(?:comfortableness's)|(?:commemoration's)|(?:commercialism's)|(?:commercialization)|(?:commercialization's)|(?:commercializing)|(?:commiseration's)|(?:commissionaires)|(?:committeewoman's)|(?:commodification)|(?:communicability)|(?:communicability's)|(?:communication's)|(?:companionship's)|(?:comparability's)|(?:compartmentalization)|(?:compartmentalization's)|(?:compartmentalize)|(?:compartmentalized)|(?:compartmentalizes)|(?:compartmentalizing)|(?:compassionately)|(?:compatibility's)|(?:competitiveness)|(?:competitiveness's)|(?:comprehensibility)|(?:comprehensibility's)|(?:comprehension's)|(?:comprehensively)|(?:comprehensiveness)|(?:comprehensiveness's)|(?:comprehensive's)|(?:compulsiveness's)|(?:computationally)|(?:computerization)|(?:computerization's)|(?:concatenation's)|(?:conceitedness's)|(?:concentration's)|(?:conceptualization)|(?:conceptualization's)|(?:conceptualizations)|(?:conceptualizing)|(?:concertmaster's)|(?:concessionaire's)|(?:concessionaires)|(?:conclusiveness's)|(?:concupiscence's)|(?:condescendingly)|(?:condescension's)|(?:conductibility's)|(?:confabulation's)|(?:confectioneries)|(?:confectionery's)|(?:confederation's)|(?:confidentiality)|(?:confidentiality's)|(?:configuration's)|(?:conflagration's)|(?:confraternities)|(?:confraternity's)|(?:confrontational)|(?:confrontation's)|(?:conglomeration's)|(?:conglomerations)|(?:congratulation's)|(?:congratulations)|(?:congregationalism)|(?:congregationalism's)|(?:Congregationalist)|(?:congregationalist)|(?:Congregationalist's)|(?:Congregationalists)|(?:congregationalist's)|(?:congregationalists)|(?:congressperson's)|(?:congresspersons)|(?:congresswoman's)|(?:conjunctivitis's)|(?:consanguinity's)|(?:conscientiously)|(?:conscientiousness)|(?:conscientiousness's)|(?:consciousnesses)|(?:consciousness's)|(?:consequentially)|(?:conservationism)|(?:conservationism's)|(?:conservationist)|(?:conservationist's)|(?:conservationists)|(?:considerateness)|(?:considerateness's)|(?:consideration's)|(?:consolidation's)|(?:conspicuousness)|(?:conspicuousness's)|(?:conspiratorially)|(?:Constantinople's)|(?:constellation's)|(?:consternation's)|(?:constitutionalism)|(?:constitutionality)|(?:constitutionality's)|(?:constitutionally)|(?:constitutional's)|(?:constitutionals)|(?:constructionist)|(?:constructionist's)|(?:constructionists)|(?:constructiveness)|(?:constructiveness's)|(?:consubstantiation)|(?:consubstantiation's)|(?:contagiousness's)|(?:containerization)|(?:containerization's)|(?:contamination's)|(?:contemplation's)|(?:contemplatively)|(?:contemplative's)|(?:contemporaneity)|(?:contemporaneity's)|(?:contemporaneous)|(?:contemporaneously)|(?:contemptuousness)|(?:contemptuousness's)|(?:contentedness's)|(?:contentiousness)|(?:contentiousness's)|(?:contextualization)|(?:contextualizing)|(?:contortionist's)|(?:contraception's)|(?:contraceptive's)|(?:contradiction's)|(?:contradistinction)|(?:contradistinction's)|(?:contradistinctions)|(?:contraindicated)|(?:contraindicates)|(?:contraindicating)|(?:contraindication)|(?:contraindication's)|(?:contraindications)|(?:contravention's)|(?:controversially)|(?:convalescence's)|(?:conventionality)|(?:conventionality's)|(?:conventionalize)|(?:conventionalized)|(?:conventionalizes)|(?:conventionalizing)|(?:conversationalist)|(?:conversationalist's)|(?:conversationalists)|(?:conversationally)|(?:convertibility's)|(?:cooperativeness)|(?:cooperativeness's)|(?:correspondence's)|(?:correspondences)|(?:correspondent's)|(?:correspondingly)|(?:corroboration's)|(?:corruptibility's)|(?:cosmetologist's)|(?:cosmopolitanism)|(?:cosmopolitanism's)|(?:councilperson's)|(?:counteraction's)|(?:counterargument)|(?:counterarguments)|(?:counterattacked)|(?:counterattacking)|(?:counterattack's)|(?:counterbalanced)|(?:counterbalance's)|(?:counterbalances)|(?:counterbalancing)|(?:counterclaiming)|(?:counterclockwise)|(?:counterculture's)|(?:countercultures)|(?:counterespionage)|(?:counterespionage's)|(?:counterexamples)|(?:counterfeiter's)|(?:counterinsurgencies)|(?:counterinsurgency)|(?:counterinsurgency's)|(?:counterintelligence)|(?:counterintelligence's)|(?:countermeasure's)|(?:countermeasures)|(?:countermelodies)|(?:counteroffensive)|(?:counteroffensive's)|(?:counteroffensives)|(?:counterpetition)|(?:counterpointing)|(?:counterproductive)|(?:counterrevolution)|(?:counterrevolutionaries)|(?:counterrevolutionary)|(?:counterrevolutionary's)|(?:counterrevolution's)|(?:counterrevolutions)|(?:countersignature)|(?:countersignature's)|(?:countersignatures)|(?:counterstroke's)|(?:counterweight's)|(?:courageousness's)|(?:courteousness's)|(?:craftsmanship's)|(?:creditworthiness)|(?:credulousness's)|(?:criminologist's)|(?:cryptographer's)|(?:crystallization)|(?:crystallization's)|(?:crystallographic)|(?:crystallography)|(?:cumbersomeness's)|(?:curvaceousness's)|(?:custodianship's)|(?:customization's)|(?:Czechoslovakian)|(?:Czechoslovakian's)|(?:Czechoslovakians)|(?:Czechoslovakia's)|(?:daguerreotype's)|(?:daguerreotyping)|(?:dastardliness's)|(?:dauntlessness's)|(?:deceitfulness's)|(?:decentralization)|(?:decentralization's)|(?:deceptiveness's)|(?:declassification)|(?:declassification's)|(?:decolonization's)|(?:decommissioning)|(?:decomposition's)|(?:decompression's)|(?:deconstructionism)|(?:deconstructionist)|(?:deconstructionists)|(?:deconstruction's)|(?:deconstructions)|(?:decontaminating)|(?:decontamination)|(?:decontamination's)|(?:decriminalization)|(?:decriminalization's)|(?:decriminalizing)|(?:defectiveness's)|(?:defenestrations)|(?:defenselessness)|(?:defenselessness's)|(?:defensiveness's)|(?:deforestation's)|(?:dehumanization's)|(?:dehydrogenating)|(?:deliberateness's)|(?:deliciousness's)|(?:deliriousness's)|(?:demagnetization)|(?:demagnetization's)|(?:demilitarization)|(?:demilitarization's)|(?:demobilization's)|(?:democratization)|(?:democratization's)|(?:demographically)|(?:demonetization's)|(?:demonstrability)|(?:demonstration's)|(?:demonstratively)|(?:demonstrativeness)|(?:demonstrativeness's)|(?:demonstrative's)|(?:demoralization's)|(?:demystification)|(?:demystification's)|(?:denationalization)|(?:denationalizing)|(?:denitrification)|(?:deodorization's)|(?:departmentalization)|(?:departmentalization's)|(?:departmentalize)|(?:departmentalized)|(?:departmentalizes)|(?:departmentalizing)|(?:dependability's)|(?:depersonalizing)|(?:depolarization's)|(?:depressurization)|(?:dermatologist's)|(?:desalinization's)|(?:descriptiveness)|(?:descriptiveness's)|(?:desegregation's)|(?:desensitization)|(?:desensitization's)|(?:desertification)|(?:desirableness's)|(?:desperateness's)|(?:dessertspoonful)|(?:dessertspoonfuls)|(?:destabilization)|(?:destabilization's)|(?:destructibility)|(?:destructibility's)|(?:destructiveness)|(?:destructiveness's)|(?:deterioration's)|(?:determination's)|(?:detoxification's)|(?:developmentally)|(?:dexterousness's)|(?:diagnostician's)|(?:diagrammatically)|(?:differentiating)|(?:differentiation)|(?:differentiation's)|(?:digestibility's)|(?:disadvantageous)|(?:disadvantageously)|(?:disaffiliation's)|(?:disagreeableness)|(?:disagreeableness's)|(?:disappearance's)|(?:disappointingly)|(?:disappointment's)|(?:disappointments)|(?:disapprobation's)|(?:disarrangement's)|(?:disassociation's)|(?:disciplinarian's)|(?:disciplinarians)|(?:discoloration's)|(?:discombobulated)|(?:discombobulates)|(?:discombobulating)|(?:discombobulation)|(?:discombobulation's)|(?:disconcertingly)|(?:disconnectedness)|(?:disconnectedness's)|(?:disconnection's)|(?:discontentment's)|(?:discontinuance's)|(?:discontinuances)|(?:discontinuation)|(?:discontinuation's)|(?:discontinuations)|(?:discontinuities)|(?:discontinuity's)|(?:discontinuously)|(?:discountenanced)|(?:discountenances)|(?:discountenancing)|(?:discouragement's)|(?:discouragements)|(?:discrimination's)|(?:discriminator's)|(?:discursiveness's)|(?:disembarkation's)|(?:disembodiment's)|(?:disembowelment's)|(?:disenchantment's)|(?:disenfranchised)|(?:disenfranchisement)|(?:disenfranchisement's)|(?:disenfranchises)|(?:disenfranchising)|(?:disengagement's)|(?:disentanglement)|(?:disentanglement's)|(?:disequilibrium's)|(?:disestablishing)|(?:disestablishment)|(?:disestablishment's)|(?:disfigurement's)|(?:disfranchisement)|(?:disfranchisement's)|(?:disgracefulness)|(?:disgracefulness's)|(?:disgruntlement's)|(?:dishearteningly)|(?:disillusionment)|(?:disillusionment's)|(?:disinclination's)|(?:disinformation's)|(?:disinheritance's)|(?:disintegration's)|(?:disinterestedly)|(?:disinterestedness)|(?:disinterestedness's)|(?:disinvestment's)|(?:disjointedness's)|(?:dismantlement's)|(?:dismemberment's)|(?:disorderliness's)|(?:disorganization)|(?:disorganization's)|(?:disorientation's)|(?:disparagement's)|(?:dispassionately)|(?:dispossession's)|(?:disproportional)|(?:disproportionate)|(?:disproportionately)|(?:disproportion's)|(?:disqualification)|(?:disqualification's)|(?:disqualifications)|(?:disrespectfully)|(?:dissatisfaction)|(?:dissatisfaction's)|(?:dissemination's)|(?:dissimilarities)|(?:dissimilarity's)|(?:dissimilitude's)|(?:dissimulation's)|(?:dissoluteness's)|(?:distastefulness)|(?:distastefulness's)|(?:distinctiveness)|(?:distinctiveness's)|(?:distinguishable)|(?:distributorship)|(?:distributorships)|(?:diversification)|(?:diversification's)|(?:diverticulitis's)|(?:Dnepropetrovsk's)|(?:documentation's)|(?:domestication's)|(?:downheartedness)|(?:downheartedness's)|(?:draftsmanship's)|(?:dramatization's)|(?:ecclesiastically)|(?:educationalists)|(?:effectiveness's)|(?:effervescence's)|(?:efflorescence's)|(?:effortlessness's)|(?:egalitarianism's)|(?:egocentricity's)|(?:egregiousness's)|(?:elaborateness's)|(?:electrification)|(?:electrification's)|(?:electrocardiogram)|(?:electrocardiogram's)|(?:electrocardiograms)|(?:electrocardiograph)|(?:electrocardiograph's)|(?:electrocardiographs)|(?:electrocardiography)|(?:electrocardiography's)|(?:electrocution's)|(?:electrodynamics)|(?:electroencephalogram)|(?:electroencephalogram's)|(?:electroencephalograms)|(?:electroencephalograph)|(?:electroencephalographic)|(?:electroencephalograph's)|(?:electroencephalographs)|(?:electroencephalography)|(?:electroencephalography's)|(?:electrologist's)|(?:electromagnetic)|(?:electromagnetically)|(?:electromagnetism)|(?:electromagnetism's)|(?:electromagnet's)|(?:electrostatics's)|(?:elephantiasis's)|(?:embarrassment's)|(?:embellishment's)|(?:emulsification's)|(?:encapsulation's)|(?:encouragement's)|(?:endocrinologist)|(?:endocrinologist's)|(?:endocrinologists)|(?:endocrinology's)|(?:enfranchisement)|(?:enfranchisement's)|(?:enlightenment's)|(?:entertainment's)|(?:enthusiastically)|(?:entrepreneurial)|(?:entrepreneurship)|(?:environmentalism)|(?:environmentalism's)|(?:environmentalist)|(?:environmentalist's)|(?:environmentalists)|(?:environmentally)|(?:epidemiological)|(?:epidemiologist's)|(?:epidemiologists)|(?:epistemological)|(?:equestrianism's)|(?:equivocalness's)|(?:establishment's)|(?:ethnocentrism's)|(?:ethnographically)|(?:euphemistically)|(?:evangelicalism's)|(?:exclusiveness's)|(?:excommunicating)|(?:excommunication)|(?:excommunication's)|(?:excommunications)|(?:excursiveness's)|(?:exemplification)|(?:exemplification's)|(?:exemplifications)|(?:exhaustiveness's)|(?:exhibitionism's)|(?:exhibitionist's)|(?:existentialism's)|(?:existentialist's)|(?:existentialists)|(?:expansiveness's)|(?:expectoration's)|(?:expeditiousness)|(?:expeditiousness's)|(?:expensiveness's)|(?:experimentation)|(?:experimentation's)|(?:explosiveness's)|(?:expostulation's)|(?:expressionism's)|(?:expressionistic)|(?:expressionist's)|(?:expressionlessly)|(?:expressiveness's)|(?:expropriation's)|(?:exquisiteness's)|(?:extemporaneously)|(?:extemporaneousness)|(?:extemporaneousness's)|(?:extemporization)|(?:extemporization's)|(?:extensiveness's)|(?:extermination's)|(?:externalization)|(?:externalization's)|(?:externalizations)|(?:extracurricular)|(?:extraordinarily)|(?:extrapolation's)|(?:extraterrestrial)|(?:extraterrestrial's)|(?:extraterrestrials)|(?:extraterritorial)|(?:extraterritoriality)|(?:extraterritoriality's)|(?:facetiousness's)|(?:faithlessness's)|(?:falsification's)|(?:familiarization)|(?:familiarization's)|(?:farsightedness's)|(?:fastidiousness's)|(?:faultlessness's)|(?:featherbedding's)|(?:featherweight's)|(?:federalization's)|(?:ferociousness's)|(?:fertilization's)|(?:fictionalization)|(?:fictionalization's)|(?:fictionalizations)|(?:Finnbogadottir's)|(?:flibbertigibbet)|(?:flibbertigibbet's)|(?:flibbertigibbets)|(?:flirtatiousness)|(?:flirtatiousness's)|(?:foolhardiness's)|(?:foreknowledge's)|(?:foresightedness)|(?:foresightedness's)|(?:forgetfulness's)|(?:formalization's)|(?:forthrightness's)|(?:fortification's)|(?:fortuitousness's)|(?:fortuneteller's)|(?:fortunetelling's)|(?:fossilization's)|(?:fractiousness's)|(?:fragmentation's)|(?:fraternization's)|(?:frightfulness's)|(?:frivolousness's)|(?:fruitlessness's)|(?:functionalities)|(?:fundamentalism's)|(?:fundamentalist's)|(?:fundamentalists)|(?:galvanization's)|(?:garrulousness's)|(?:gastroenteritis)|(?:gastroenteritis's)|(?:Gastroenterology)|(?:gastrointestinal)|(?:gastronomically)|(?:generalissimo's)|(?:generalization's)|(?:generalizations)|(?:gentrification's)|(?:gerontologist's)|(?:gerrymandering's)|(?:gesticulation's)|(?:Gewurztraminer's)|(?:glamorization's)|(?:globalization's)|(?:glorification's)|(?:gracelessness's)|(?:grandchildren's)|(?:granddaughter's)|(?:grandiloquence's)|(?:grantsmanship's)|(?:gratification's)|(?:gratuitousness's)|(?:gregariousness's)|(?:grotesqueness's)|(?:groundbreaking's)|(?:groundbreakings)|(?:guilelessness's)|(?:hairsplitting's)|(?:halfheartedness)|(?:halfheartedness's)|(?:hallucination's)|(?:hallucinogenic's)|(?:hallucinogenics)|(?:haphazardness's)|(?:hardheadedness's)|(?:hardheartedness)|(?:hardheartedness's)|(?:harmoniousness's)|(?:harmonization's)|(?:harpsichordist's)|(?:harpsichordists)|(?:healthfulness's)|(?:heartlessness's)|(?:heartsickness's)|(?:Hellenization's)|(?:hermaphrodite's)|(?:Hermaphroditus's)|(?:herpetologist's)|(?:heterogeneity's)|(?:heterogeneously)|(?:heterosexuality)|(?:heterosexuality's)|(?:highhandedness's)|(?:hilariousness's)|(?:historiographer)|(?:historiographer's)|(?:historiographers)|(?:historiography's)|(?:homeschooling's)|(?:homogenization's)|(?:homosexuality's)|(?:honorableness's)|(?:horticulturalist)|(?:horticulturalists)|(?:horticulturist's)|(?:horticulturists)|(?:hospitalization)|(?:hospitalization's)|(?:hospitalizations)|(?:hotheadedness's)|(?:housebreaking's)|(?:housecleaning's)|(?:housemistresses)|(?:Huitzilopotchli)|(?:Huitzilopotchli's)|(?:humanitarianism)|(?:humanitarianism's)|(?:humidification's)|(?:humorlessness's)|(?:hundredweight's)|(?:hybridization's)|(?:hydrocephalus's)|(?:hydrodynamics's)|(?:hydroelectrically)|(?:hydroelectricity)|(?:hydroelectricity's)|(?:hydrogenation's)|(?:hyperactivity's)|(?:hypercritically)|(?:hyperglycemia's)|(?:hyperparathyroidism)|(?:hypersensitiveness)|(?:hypersensitiveness's)|(?:hypersensitivities)|(?:hypersensitivity)|(?:hypersensitivity's)|(?:hyperthyroidism)|(?:hyperthyroidism's)|(?:hyperventilated)|(?:hyperventilates)|(?:hyperventilating)|(?:hyperventilation)|(?:hyperventilation's)|(?:hypnotherapists)|(?:hypochondriac's)|(?:hypothyroidism's)|(?:ichthyologist's)|(?:identification's)|(?:identifications)|(?:idiosyncratically)|(?:illustriousness)|(?:illustriousness's)|(?:imitativeness's)|(?:immaculateness's)|(?:immateriality's)|(?:immaterialness's)|(?:immediateness's)|(?:immobilization's)|(?:immunodeficiency)|(?:immunodeficiency's)|(?:immunodeficient)|(?:immunoglobulins)|(?:impassibility's)|(?:impassiveness's)|(?:impeccability's)|(?:impecuniousness)|(?:impecuniousness's)|(?:impenetrability)|(?:impenetrability's)|(?:imperceptibility)|(?:imperceptibility's)|(?:imperfectness's)|(?:imperialistically)|(?:imperiousness's)|(?:impermeability's)|(?:impersonation's)|(?:imperturbability)|(?:imperturbability's)|(?:impetuousness's)|(?:implacability's)|(?:implausibilities)|(?:implausibility's)|(?:implementation's)|(?:implementations)|(?:impossibilities)|(?:impossibility's)|(?:impoverishment's)|(?:impracticability)|(?:impracticality's)|(?:impreciseness's)|(?:impregnability's)|(?:impressibility's)|(?:impressionability)|(?:impressionability's)|(?:impressionism's)|(?:impressionistic)|(?:impressionist's)|(?:impressiveness's)|(?:improbabilities)|(?:improbability's)|(?:improvisational)|(?:improvisation's)|(?:impulsiveness's)|(?:inaccessibility)|(?:inaccessibility's)|(?:inadmissibility)|(?:inadmissibility's)|(?:inadvisability's)|(?:inalienability's)|(?:inanimateness's)|(?:inappropriately)|(?:inappropriateness)|(?:inappropriateness's)|(?:inarticulateness)|(?:inarticulateness's)|(?:inattentiveness)|(?:inattentiveness's)|(?:incandescence's)|(?:incarceration's)|(?:incestuousness's)|(?:inclusiveness's)|(?:incommensurately)|(?:incompatibilities)|(?:incompatibility)|(?:incompatibility's)|(?:incompleteness's)|(?:incomprehensibility)|(?:incomprehensibility's)|(?:incomprehensible)|(?:incomprehensibly)|(?:incomprehension)|(?:incomprehension's)|(?:inconceivability)|(?:inconceivability's)|(?:inconclusiveness)|(?:inconclusiveness's)|(?:incongruousness)|(?:incongruousness's)|(?:inconsequential)|(?:inconsequentially)|(?:inconsiderately)|(?:inconsiderateness)|(?:inconsiderateness's)|(?:inconsideration)|(?:inconsideration's)|(?:inconsistencies)|(?:inconsistency's)|(?:inconspicuously)|(?:inconspicuousness)|(?:inconspicuousness's)|(?:incontestability)|(?:incontestability's)|(?:incontrovertible)|(?:incontrovertibly)|(?:inconvenience's)|(?:inconveniencing)|(?:incorporation's)|(?:incorrectness's)|(?:incorrigibility)|(?:incorrigibility's)|(?:incorruptibility)|(?:incorruptibility's)|(?:incredibility's)|(?:incrementalist's)|(?:incrementalists)|(?:incrimination's)|(?:indecisiveness's)|(?:indefiniteness's)|(?:indemnification)|(?:indemnification's)|(?:indemnifications)|(?:indestructibility)|(?:indestructibility's)|(?:indeterminacy's)|(?:indeterminately)|(?:indiscriminately)|(?:indispensability)|(?:indispensability's)|(?:indispensable's)|(?:indisposition's)|(?:indissolubility)|(?:indistinctness's)|(?:indistinguishable)|(?:indistinguishably)|(?:individualism's)|(?:individualistic)|(?:individualistically)|(?:individualist's)|(?:individuality's)|(?:individualization)|(?:individualization's)|(?:individualizing)|(?:individuation's)|(?:indivisibility's)|(?:indoctrination's)|(?:industrialism's)|(?:industrialist's)|(?:industrialization)|(?:industrialization's)|(?:industrializing)|(?:industriousness)|(?:industriousness's)|(?:ineffectiveness)|(?:ineffectiveness's)|(?:ineligibility's)|(?:inevitability's)|(?:inexpensiveness)|(?:inexpensiveness's)|(?:inextinguishable)|(?:infallibility's)|(?:infectiousness's)|(?:infinitesimally)|(?:infinitesimal's)|(?:inflammability's)|(?:inflexibility's)|(?:inflorescence's)|(?:informativeness)|(?:informativeness's)|(?:infrastructural)|(?:infrastructure's)|(?:infrastructures)|(?:ingeniousness's)|(?:ingenuousness's)|(?:injudiciousness)|(?:injudiciousness's)|(?:innocuousness's)|(?:inoffensiveness)|(?:inoffensiveness's)|(?:inquisitiveness)|(?:inquisitiveness's)|(?:insatiability's)|(?:inscrutability's)|(?:inscrutableness)|(?:inscrutableness's)|(?:insensibility's)|(?:insensitivity's)|(?:inseparability's)|(?:insidiousness's)|(?:insignificance's)|(?:insignificantly)|(?:instantaneously)|(?:institutionalization)|(?:institutionalization's)|(?:institutionalize)|(?:institutionalized)|(?:institutionalizes)|(?:institutionalizing)|(?:institutionally)|(?:instrumentalist)|(?:instrumentalist's)|(?:instrumentalists)|(?:instrumentality)|(?:instrumentality's)|(?:instrumentation)|(?:instrumentation's)|(?:insubordination)|(?:insubordination's)|(?:insubstantially)|(?:insufficiency's)|(?:insurrectionist)|(?:insurrectionist's)|(?:insurrectionists)|(?:intangibility's)|(?:intellectualism)|(?:intellectualism's)|(?:intellectualize)|(?:intellectualized)|(?:intellectualizes)|(?:intellectualizing)|(?:intelligentsia's)|(?:intelligibility)|(?:intelligibility's)|(?:intensification)|(?:intensification's)|(?:intensiveness's)|(?:interchangeability)|(?:interchangeable)|(?:interchangeably)|(?:intercollegiate)|(?:intercommunicate)|(?:intercommunicated)|(?:intercommunicates)|(?:intercommunicating)|(?:intercommunication)|(?:intercommunication's)|(?:interconnecting)|(?:interconnection)|(?:interconnection's)|(?:interconnections)|(?:intercontinental)|(?:interdenominational)|(?:interdepartmental)|(?:interdependence)|(?:interdependence's)|(?:interdependently)|(?:interdisciplinary)|(?:intergovernmental)|(?:intermarriage's)|(?:internalization)|(?:internalization's)|(?:Internationale's)|(?:internationalism)|(?:internationalism's)|(?:internationalist)|(?:internationalist's)|(?:internationalists)|(?:internationalization)|(?:internationalize)|(?:internationalized)|(?:internationalizes)|(?:internationalizing)|(?:internationally)|(?:international's)|(?:interpenetrated)|(?:interpenetrates)|(?:interpenetrating)|(?:interpenetration)|(?:interpolation's)|(?:interposition's)|(?:interpretation's)|(?:interpretations)|(?:interrelation's)|(?:interrelationship)|(?:interrelationship's)|(?:interrelationships)|(?:interrogation's)|(?:interrogatively)|(?:interrogative's)|(?:interrogatories)|(?:interrogatory's)|(?:interscholastic)|(?:interspersion's)|(?:interventionism)|(?:interventionism's)|(?:interventionist)|(?:interventionist's)|(?:interventionists)|(?:intractability's)|(?:intransigence's)|(?:introspection's)|(?:introspectively)|(?:intrusiveness's)|(?:intuitiveness's)|(?:invariability's)|(?:inventiveness's)|(?:investigation's)|(?:invidiousness's)|(?:invincibility's)|(?:inviolability's)|(?:involuntariness)|(?:involuntariness's)|(?:invulnerability)|(?:invulnerability's)|(?:irrationality's)|(?:irreconcilability)|(?:irreconcilability's)|(?:irresoluteness's)|(?:irresponsibility)|(?:irresponsibility's)|(?:italicization's)|(?:jollification's)|(?:judiciousness's)|(?:jurisprudence's)|(?:justification's)|(?:juxtaposition's)|(?:kaffeeklatsches)|(?:kaffeeklatsch's)|(?:kaleidoscopically)|(?:kindergartner's)|(?:kindheartedness)|(?:kindheartedness's)|(?:Knickerbocker's)|(?:knickerbockers's)|(?:laboriousness's)|(?:lackadaisically)|(?:lasciviousness's)|(?:latitudinarian's)|(?:latitudinarians)|(?:laughingstock's)|(?:lecherousness's)|(?:legitimization's)|(?:leisureliness's)|(?:levelheadedness)|(?:levelheadedness's)|(?:lexicographer's)|(?:lexicographical)|(?:liberalization's)|(?:liberalizations)|(?:licentiousness's)|(?:Liebfraumilch's)|(?:Liechtensteiner)|(?:Liechtensteiner's)|(?:Liechtensteiners)|(?:Liechtenstein's)|(?:lightheartedness)|(?:lightheartedness's)|(?:limitlessness's)|(?:lithographically)|(?:litigiousness's)|(?:loathsomeness's)|(?:loquaciousness's)|(?:lucrativeness's)|(?:ludicrousness's)|(?:lugubriousness's)|(?:luxuriousness's)|(?:Machiavellian's)|(?:macroeconomics's)|(?:magnetization's)|(?:magnification's)|(?:magniloquence's)|(?:maintainability)|(?:majoritarianism)|(?:maladjustment's)|(?:maladministration)|(?:maladroitness's)|(?:maliciousness's)|(?:manageability's)|(?:maneuverability)|(?:maneuverability's)|(?:manifestation's)|(?:manufacturing's)|(?:marginalization)|(?:marginalization's)|(?:marketability's)|(?:marriageability)|(?:marriageability's)|(?:masochistically)|(?:Massachusetts's)|(?:materialistically)|(?:materialization)|(?:materialization's)|(?:mathematician's)|(?:matriculation's)|(?:meaningfulness's)|(?:meaninglessness)|(?:meaninglessness's)|(?:mechanistically)|(?:mechanization's)|(?:Mediterranean's)|(?:mellifluousness)|(?:mellifluousness's)|(?:melodiousness's)|(?:melodramatically)|(?:melodramatics's)|(?:Mephistopheles's)|(?:merchandising's)|(?:mercilessness's)|(?:Mercurochrome's)|(?:meretriciousness)|(?:meretriciousness's)|(?:meritoriousness)|(?:meritoriousness's)|(?:Messerschmidt's)|(?:metamorphosis's)|(?:metempsychosis's)|(?:meteorologist's)|(?:methamphetamine)|(?:methamphetamine's)|(?:methodicalness's)|(?:methodologically)|(?:meticulousness's)|(?:microaggression)|(?:microaggression's)|(?:microaggressions)|(?:microbiological)|(?:microbiologist's)|(?:microbiologists)|(?:microcomputer's)|(?:microeconomics's)|(?:microelectronic)|(?:microelectronics)|(?:microelectronics's)|(?:micromanagement)|(?:micromanagement's)|(?:micrometeorite's)|(?:micrometeorites)|(?:microorganism's)|(?:microprocessor's)|(?:microprocessors)|(?:microscopically)|(?:militarization's)|(?:millionairesses)|(?:miniaturization)|(?:miniaturization's)|(?:misanthropically)|(?:misanthropist's)|(?:misapplication's)|(?:misapplications)|(?:misapprehending)|(?:misapprehension)|(?:misapprehension's)|(?:misapprehensions)|(?:misappropriated)|(?:misappropriates)|(?:misappropriating)|(?:misappropriation)|(?:misappropriation's)|(?:misappropriations)|(?:miscalculation's)|(?:miscalculations)|(?:miscegenation's)|(?:miscellaneously)|(?:mischievousness)|(?:mischievousness's)|(?:miscommunication)|(?:miscommunications)|(?:misconception's)|(?:misconstruction)|(?:misconstruction's)|(?:misconstructions)|(?:miserableness's)|(?:misgovernment's)|(?:misinformation's)|(?:misinterpretation)|(?:misinterpretation's)|(?:misinterpretations)|(?:misinterpreting)|(?:mismanagement's)|(?:mispronunciation)|(?:mispronunciation's)|(?:mispronunciations)|(?:misrepresentation)|(?:misrepresentation's)|(?:misrepresentations)|(?:misrepresenting)|(?:Mississippian's)|(?:misunderstanding)|(?:misunderstanding's)|(?:misunderstandings)|(?:modernization's)|(?:Mohammedanism's)|(?:mollification's)|(?:momentariness's)|(?:momentousness's)|(?:monocotyledonous)|(?:monocotyledon's)|(?:mononucleosis's)|(?:monopolization's)|(?:monotonousness's)|(?:monounsaturated)|(?:mortification's)|(?:motionlessness's)|(?:mountaineering's)|(?:Muhammadanism's)|(?:multiculturalism)|(?:multiculturalism's)|(?:multidimensional)|(?:multidisciplinary)|(?:multifariousness)|(?:multifariousness's)|(?:multilingualism)|(?:multilingualism's)|(?:multimillionaire)|(?:multimillionaire's)|(?:multimillionaires)|(?:multinational's)|(?:multiplication's)|(?:multiplications)|(?:multiprocessing)|(?:multiprocessor's)|(?:multiprocessors)|(?:mummification's)|(?:mysteriousness's)|(?:mystification's)|(?:nanotechnologies)|(?:nanotechnology's)|(?:narcotization's)|(?:nationalistically)|(?:nationalization)|(?:nationalization's)|(?:nationalizations)|(?:naturalization's)|(?:nearsightedness)|(?:nearsightedness's)|(?:Nebuchadnezzar's)|(?:nefariousness's)|(?:neglectfulness's)|(?:negotiability's)|(?:neighborliness's)|(?:neoclassicism's)|(?:neocolonialism's)|(?:neocolonialist's)|(?:neocolonialists)|(?:neoconservative)|(?:neoconservative's)|(?:neoconservatives)|(?:nervelessness's)|(?:Netzahualcoyotl)|(?:Netzahualcoyotl's)|(?:neurotransmitter)|(?:neurotransmitter's)|(?:neurotransmitters)|(?:neutralization's)|(?:newspaperwoman's)|(?:newsworthiness's)|(?:niggardliness's)|(?:nitrification's)|(?:nitrocellulose's)|(?:nitroglycerin's)|(?:noiselessness's)|(?:nonacceptance's)|(?:nonadministrative)|(?:nonaggression's)|(?:nonappearance's)|(?:nonattendance's)|(?:nonavailability)|(?:nonavailability's)|(?:nonbelligerent's)|(?:nonbelligerents)|(?:noncommercial's)|(?:noncommunicable)|(?:noncompliance's)|(?:noncomprehending)|(?:nonconformist's)|(?:nonconformity's)|(?:nonconstructive)|(?:noncontributing)|(?:noncontributory)|(?:noncontroversial)|(?:noncooperation's)|(?:nondeductible's)|(?:nondenominational)|(?:nondepartmental)|(?:nondepreciating)|(?:nondisciplinary)|(?:nondisclosure's)|(?:nondiscrimination)|(?:nondiscrimination's)|(?:nondiscriminatory)|(?:nonequivalent's)|(?:nonexchangeable)|(?:nongovernmental)|(?:noninflammatory)|(?:noninflationary)|(?:nonintellectual)|(?:nonintellectual's)|(?:nonintellectuals)|(?:noninterchangeable)|(?:noninterference)|(?:noninterference's)|(?:nonintervention)|(?:nonintervention's)|(?:nonintoxicating)|(?:nonobservance's)|(?:nonoccupational)|(?:nonparticipant's)|(?:nonparticipants)|(?:nonparticipating)|(?:nonperformance's)|(?:nonprescription)|(?:nonprofessional)|(?:nonprofessional's)|(?:nonprofessionals)|(?:nonproliferation)|(?:nonproliferation's)|(?:nonreciprocal's)|(?:nonreciprocating)|(?:nonrecognition's)|(?:nonrepresentational)|(?:nonresistance's)|(?:nonreturnable's)|(?:nonspecialist's)|(?:nonspecializing)|(?:nonsympathizer's)|(?:nontransferable)|(?:normalization's)|(?:noteworthiness's)|(?:notwithstanding)|(?:nullification's)|(?:nutritiousness's)|(?:objectification)|(?:objectiveness's)|(?:obliviousness's)|(?:obnoxiousness's)|(?:obsequiousness's)|(?:obsessiveness's)|(?:obstreperousness)|(?:obstreperousness's)|(?:obstructionism's)|(?:obstructionist's)|(?:obstructionists)|(?:obstructiveness)|(?:obstructiveness's)|(?:obtrusiveness's)|(?:oceanographer's)|(?:offensiveness's)|(?:offhandedness's)|(?:officiousness's)|(?:oleomargarine's)|(?:oligonucleotide)|(?:oligonucleotides)|(?:omnivorousness's)|(?:openhandedness's)|(?:ophthalmologist)|(?:ophthalmologist's)|(?:ophthalmologists)|(?:ophthalmology's)|(?:opportunistically)|(?:oppressiveness's)|(?:orchestration's)|(?:organizationally)|(?:ornamentation's)|(?:ornithologist's)|(?:orthographically)|(?:osteoarthritis's)|(?:outlandishness's)|(?:outspokenness's)|(?:overabundance's)|(?:overcapitalized)|(?:overcapitalizes)|(?:overcapitalizing)|(?:overcompensated)|(?:overcompensates)|(?:overcompensating)|(?:overcompensation)|(?:overcompensation's)|(?:overconfidence's)|(?:overconscientious)|(?:overemphasizing)|(?:overenthusiastic)|(?:overestimation's)|(?:overgeneralized)|(?:overgeneralizes)|(?:overgeneralizing)|(?:overindulgence's)|(?:overpopulation's)|(?:overproduction's)|(?:oversensitiveness)|(?:oversensitiveness's)|(?:oversimplification)|(?:oversimplification's)|(?:oversimplifications)|(?:oversimplifying)|(?:overspecialization)|(?:overspecialization's)|(?:overspecialized)|(?:overspecializes)|(?:overspecializing)|(?:overstatement's)|(?:overstimulating)|(?:oversubscribing)|(?:palatalization's)|(?:paleontologist's)|(?:paleontologists)|(?:parallelogram's)|(?:paraphernalia's)|(?:paraprofessional)|(?:paraprofessional's)|(?:paraprofessionals)|(?:parapsychologist)|(?:parapsychologist's)|(?:parapsychologists)|(?:parapsychology's)|(?:parasympathetic)|(?:parasympathetics)|(?:parenthetically)|(?:parliamentarian)|(?:parliamentarian's)|(?:parliamentarians)|(?:parthenogenesis)|(?:parthenogenesis's)|(?:participation's)|(?:particleboard's)|(?:particularities)|(?:particularity's)|(?:particularization)|(?:particularization's)|(?:particularizing)|(?:passionflower's)|(?:pasteurization's)|(?:paterfamiliases)|(?:paterfamilias's)|(?:pedestrianization)|(?:pedestrianizing)|(?:penetrability's)|(?:Pennsylvanian's)|(?:penuriousness's)|(?:perambulation's)|(?:perceptiveness's)|(?:percussionist's)|(?:peregrination's)|(?:perfectibility's)|(?:perfectionism's)|(?:perfectionist's)|(?:permissiveness's)|(?:perniciousness's)|(?:perpendicularity)|(?:perpendicularity's)|(?:perpendicularly)|(?:perpendicular's)|(?:personification)|(?:personification's)|(?:personifications)|(?:perspicaciously)|(?:persuasiveness's)|(?:pervasiveness's)|(?:pessimistically)|(?:petrochemical's)|(?:phantasmagoria's)|(?:phantasmagorias)|(?:phantasmagorical)|(?:pharmaceutical's)|(?:pharmaceuticals)|(?:pharmaceutics's)|(?:pharmacological)|(?:pharmacologist's)|(?:pharmacologists)|(?:pharmacopoeia's)|(?:phenobarbital's)|(?:phenomenological)|(?:philanthropically)|(?:philanthropist's)|(?:philanthropists)|(?:philosophically)|(?:philosophizer's)|(?:phosphodiesterase)|(?:phosphorescence)|(?:phosphorescence's)|(?:phosphorescently)|(?:phosphorylation)|(?:photoelectrically)|(?:photoengraver's)|(?:photoengraving's)|(?:photoengravings)|(?:photofinishing's)|(?:photographically)|(?:photojournalism)|(?:photojournalism's)|(?:photojournalist)|(?:photojournalist's)|(?:photojournalists)|(?:photosynthesis's)|(?:photosynthesize)|(?:photosynthesized)|(?:photosynthesizes)|(?:photosynthesizing)|(?:phototypesetter)|(?:phototypesetting)|(?:physiologically)|(?:physiotherapist)|(?:physiotherapist's)|(?:physiotherapists)|(?:physiotherapy's)|(?:picturesqueness)|(?:picturesqueness's)|(?:pigheadedness's)|(?:plainclothesman)|(?:plainclothesman's)|(?:plainclothesmen)|(?:plenipotentiaries)|(?:plenipotentiary)|(?:plenipotentiary's)|(?:pluralization's)|(?:pointlessness's)|(?:poliomyelitis's)|(?:politicization's)|(?:polymerization's)|(?:polypropylene's)|(?:polyunsaturated)|(?:polyunsaturates)|(?:ponderousness's)|(?:Pontchartrain's)|(?:popularization's)|(?:pornographically)|(?:possessiveness's)|(?:postconsonantal)|(?:postmodernism's)|(?:postmodernist's)|(?:powerlessness's)|(?:practicability's)|(?:praiseworthiness)|(?:praiseworthiness's)|(?:preadolescence's)|(?:preadolescences)|(?:prearrangement's)|(?:precariousness's)|(?:precipitation's)|(?:precociousness's)|(?:preconception's)|(?:preconditioning)|(?:predestination's)|(?:predetermination)|(?:predetermination's)|(?:predeterminer's)|(?:predictability's)|(?:predisposition's)|(?:predispositions)|(?:prefabrication's)|(?:prehistorically)|(?:prekindergarten)|(?:prekindergarten's)|(?:prekindergartens)|(?:premeditation's)|(?:preoccupation's)|(?:preponderance's)|(?:prepositionally)|(?:prepossession's)|(?:prepubescence's)|(?:preregistration)|(?:preregistration's)|(?:Presbyterianism)|(?:Presbyterianism's)|(?:Presbyterianisms)|(?:preservationist)|(?:preservationist's)|(?:preservationists)|(?:pressurization's)|(?:prestidigitation)|(?:prestidigitation's)|(?:presumptuousness)|(?:presumptuousness's)|(?:presupposition's)|(?:presuppositions)|(?:pretentiousness)|(?:pretentiousness's)|(?:preternaturally)|(?:prevarication's)|(?:primitiveness's)|(?:primogeniture's)|(?:privatization's)|(?:prizefighting's)|(?:problematically)|(?:procrastinating)|(?:procrastination)|(?:procrastination's)|(?:procrastinator's)|(?:procrastinators)|(?:productiveness's)|(?:professionalism)|(?:professionalism's)|(?:professionalization)|(?:professionalize)|(?:professionalized)|(?:professionalizes)|(?:professionalizing)|(?:professorship's)|(?:profitability's)|(?:prognosticating)|(?:prognostication)|(?:prognostication's)|(?:prognostications)|(?:prognosticator's)|(?:prognosticators)|(?:progressiveness)|(?:progressiveness's)|(?:prohibitionist's)|(?:prohibitionists)|(?:projectionist's)|(?:proliferation's)|(?:pronouncement's)|(?:pronunciation's)|(?:proportionality)|(?:proportionately)|(?:proprietorially)|(?:proprietorship's)|(?:protectionism's)|(?:protectionist's)|(?:protectiveness's)|(?:Protestantism's)|(?:provincialism's)|(?:provocativeness)|(?:provocativeness's)|(?:pseudoscience's)|(?:psychedelically)|(?:psychoanalysis's)|(?:psychoanalyst's)|(?:psychoanalytical)|(?:psychoanalytically)|(?:psychoanalyzing)|(?:psychologically)|(?:psychoneurosis's)|(?:psychopathology)|(?:psychopharmacology)|(?:psychotherapies)|(?:psychotherapist)|(?:psychotherapist's)|(?:psychotherapists)|(?:psychotherapy's)|(?:pugnaciousness's)|(?:pulchritudinous)|(?:pulverization's)|(?:punctiliousness)|(?:punctiliousness's)|(?:purposefulness's)|(?:purposelessness)|(?:pusillanimity's)|(?:pusillanimously)|(?:quadrilateral's)|(?:quadruplicate's)|(?:quadruplicating)|(?:quadruplication)|(?:quadruplication's)|(?:qualification's)|(?:quantification's)|(?:quarrelsomeness)|(?:quarrelsomeness's)|(?:quartermaster's)|(?:querulousness's)|(?:questionnaire's)|(?:quintessentially)|(?:radicalization's)|(?:radioactivity's)|(?:radiotelegraph's)|(?:radiotelegraphs)|(?:radiotelegraphy)|(?:radiotelegraphy's)|(?:radiotelephone's)|(?:radiotelephones)|(?:radiotherapist's)|(?:radiotherapists)|(?:rambunctiousness)|(?:rambunctiousness's)|(?:randomization's)|(?:rapaciousness's)|(?:rapprochement's)|(?:ratiocination's)|(?:rationalization)|(?:rationalization's)|(?:rationalizations)|(?:reaffirmation's)|(?:reafforestation)|(?:reapplication's)|(?:reappointment's)|(?:reapportionment)|(?:reapportionment's)|(?:rearrangement's)|(?:reasonableness's)|(?:rebelliousness's)|(?:recalcitrance's)|(?:recalculation's)|(?:recapitalization)|(?:recapitulation's)|(?:recapitulations)|(?:receptiveness's)|(?:reciprocation's)|(?:reclassification)|(?:reclassification's)|(?:recolonization's)|(?:recommencement's)|(?:recommendation's)|(?:recommendations)|(?:recommissioning)|(?:reconciliation's)|(?:reconciliations)|(?:reconfiguration)|(?:reconfirmation's)|(?:reconfirmations)|(?:reconnaissance's)|(?:reconnaissances)|(?:reconsecration's)|(?:reconsideration)|(?:reconsideration's)|(?:reconstitution's)|(?:Reconstruction's)|(?:reconstruction's)|(?:reconstructions)|(?:recontaminating)|(?:recrimination's)|(?:recrudescence's)|(?:recrystallizing)|(?:rectification's)|(?:redevelopment's)|(?:redistribution's)|(?:reduplication's)|(?:reestablishment)|(?:reestablishment's)|(?:reexamination's)|(?:reforestation's)|(?:reformulation's)|(?:refrigeration's)|(?:refurbishment's)|(?:regimentation's)|(?:regularization's)|(?:regurgitation's)|(?:rehabilitation's)|(?:reimbursement's)|(?:reincarnation's)|(?:reincorporating)|(?:reincorporation)|(?:reincorporation's)|(?:reinforcement's)|(?:reinstatement's)|(?:reintegration's)|(?:reinterpretation)|(?:reinterpretation's)|(?:reinterpretations)|(?:reintroduction's)|(?:relentlessness's)|(?:religiousness's)|(?:relinquishment's)|(?:remarkableness's)|(?:remorselessness)|(?:remorselessness's)|(?:renegotiation's)|(?:reorganization's)|(?:reorganizations)|(?:reorientation's)|(?:repetitiousness)|(?:repetitiousness's)|(?:repetitiveness's)|(?:rephotographing)|(?:replenishment's)|(?:reprehensibility)|(?:reprehensibility's)|(?:representational)|(?:representation's)|(?:representations)|(?:representative's)|(?:representatives)|(?:republicanism's)|(?:republication's)|(?:repulsiveness's)|(?:resentfulness's)|(?:resourcefulness)|(?:resourcefulness's)|(?:respectability's)|(?:respectfulness's)|(?:responsibilities)|(?:responsibility's)|(?:responsiveness's)|(?:restrengthening)|(?:restrictiveness)|(?:restrictiveness's)|(?:restructuring's)|(?:resuscitation's)|(?:retentiveness's)|(?:retrogression's)|(?:retrospection's)|(?:retrospectively)|(?:retrospective's)|(?:reunification's)|(?:reverberation's)|(?:revitalization's)|(?:revivification's)|(?:revolutionaries)|(?:revolutionary's)|(?:revolutionist's)|(?:revolutionizing)|(?:ridiculousness's)|(?:righteousness's)|(?:ritualistically)|(?:rollerskating's)|(?:Rumpelstiltskin)|(?:Rumpelstiltskin's)|(?:rutherfordium's)|(?:sacrosanctness's)|(?:sadomasochism's)|(?:sadomasochistic)|(?:sadomasochist's)|(?:salaciousness's)|(?:sanctification's)|(?:sanctimoniously)|(?:sanctimoniousness)|(?:sanctimoniousness's)|(?:scandalmonger's)|(?:scarification's)|(?:schizophrenia's)|(?:schizophrenic's)|(?:schoolchildren's)|(?:schoolmistresses)|(?:schoolmistress's)|(?:schoolteacher's)|(?:Schwarzenegger's)|(?:Scientologist's)|(?:scintillation's)|(?:screenwriting's)|(?:scrupulousness's)|(?:scurrilousness's)|(?:seaworthiness's)|(?:secretaryship's)|(?:secretiveness's)|(?:secularization's)|(?:sedimentation's)|(?:seductiveness's)|(?:segregationist's)|(?:segregationists)|(?:seismographer's)|(?:selenographer's)|(?:semiautomatic's)|(?:semiconductor's)|(?:semiprofessional)|(?:semiprofessional's)|(?:semiprofessionals)|(?:semitransparent)|(?:sensationalism's)|(?:sensationalist's)|(?:sensationalists)|(?:sensationalized)|(?:sensationalizes)|(?:sensationalizing)|(?:senselessness's)|(?:sensitiveness's)|(?:sensitization's)|(?:sentimentalism's)|(?:sentimentalist's)|(?:sentimentalists)|(?:sentimentality's)|(?:sentimentalization)|(?:sentimentalization's)|(?:sentimentalized)|(?:sentimentalizes)|(?:sentimentalizing)|(?:septuagenarian's)|(?:septuagenarians)|(?:sequestration's)|(?:serialization's)|(?:serviceability's)|(?:servomechanism's)|(?:servomechanisms)|(?:sesquicentennial)|(?:sesquicentennial's)|(?:sesquicentennials)|(?:Shakespearean's)|(?:shamelessness's)|(?:shapelessness's)|(?:sharpshooting's)|(?:shiftlessness's)|(?:shortsightedness)|(?:shortsightedness's)|(?:Shostakovitch's)|(?:signalization's)|(?:signification's)|(?:simplification's)|(?:simplifications)|(?:skateboarding's)|(?:slaughterhouse's)|(?:slaughterhouses)|(?:sledgehammering)|(?:sleeplessness's)|(?:socialization's)|(?:socioeconomically)|(?:solemnization's)|(?:solicitousness's)|(?:solidification's)|(?:sophistication's)|(?:sorrowfulness's)|(?:soundproofing's)|(?:Souphanouvong's)|(?:specialization's)|(?:specializations)|(?:specification's)|(?:speechlessness's)|(?:sportsmanship's)|(?:sprightliness's)|(?:squeamishness's)|(?:stabilization's)|(?:standardization)|(?:standardization's)|(?:staphylococcus's)|(?:statelessness's)|(?:statesmanship's)|(?:steadfastness's)|(?:steppingstone's)|(?:sterilization's)|(?:stigmatization's)|(?:straightforward)|(?:straightforwardly)|(?:straightforwardness)|(?:straightforwardness's)|(?:straightforwards)|(?:straitjacketing)|(?:strangulation's)|(?:stratification's)|(?:strenuousness's)|(?:streptococcus's)|(?:strikebreaker's)|(?:stultification's)|(?:subconsciousness)|(?:subconsciousness's)|(?:subcontractor's)|(?:submissiveness's)|(?:subordination's)|(?:subprofessional)|(?:subprofessional's)|(?:subprofessionals)|(?:subsidization's)|(?:substantiation's)|(?:substantiations)|(?:subversiveness's)|(?:suggestibility's)|(?:suggestiveness's)|(?:sumptuousness's)|(?:superabundance's)|(?:superabundances)|(?:superannuation's)|(?:superciliousness)|(?:superciliousness's)|(?:supercomputer's)|(?:superconducting)|(?:superconductive)|(?:superconductivity)|(?:superconductivity's)|(?:superconductor's)|(?:superconductors)|(?:supererogation's)|(?:superficiality's)|(?:superfluousness)|(?:superfluousness's)|(?:superimposition)|(?:superimposition's)|(?:superintendence)|(?:superintendence's)|(?:superintendency)|(?:superintendency's)|(?:superintendent's)|(?:superintendents)|(?:supernumeraries)|(?:supernumerary's)|(?:superposition's)|(?:supersaturating)|(?:supersaturation)|(?:supersaturation's)|(?:superscription's)|(?:superstitiously)|(?:superstructure's)|(?:superstructures)|(?:supplementation)|(?:supplementation's)|(?:surrealistically)|(?:surreptitiously)|(?:surreptitiousness)|(?:surreptitiousness's)|(?:susceptibilities)|(?:susceptibility's)|(?:swashbuckling's)|(?:swordsmanship's)|(?:syllabication's)|(?:syllabification)|(?:syllabification's)|(?:symbolization's)|(?:sympathetically)|(?:symptomatically)|(?:synchronization)|(?:synchronization's)|(?:synchronizations)|(?:systematization)|(?:systematization's)|(?:tablespoonful's)|(?:talkativeness's)|(?:tantalization's)|(?:tastelessness's)|(?:tatterdemalion's)|(?:tatterdemalions)|(?:technologically)|(?:telecommunication)|(?:telecommunication's)|(?:telecommunications)|(?:telecommunications's)|(?:telecommuting's)|(?:teleconferenced)|(?:teleconference's)|(?:teleconferences)|(?:teleconferencing)|(?:teleconferencing's)|(?:telegraphically)|(?:telemarketing's)|(?:telephotography)|(?:telephotography's)|(?:teleprocessing's)|(?:teletypewriter's)|(?:teletypewriters)|(?:televangelism's)|(?:televangelist's)|(?:temperamentally)|(?:temperateness's)|(?:tempestuousness)|(?:tempestuousness's)|(?:temporariness's)|(?:tenaciousness's)|(?:tendentiousness)|(?:tendentiousness's)|(?:tenderheartedness)|(?:tenderheartedness's)|(?:tentativeness's)|(?:tercentennial's)|(?:terminologically)|(?:thanklessness's)|(?:theatricality's)|(?:therapeutically)|(?:thermodynamics's)|(?:thermoplastic's)|(?:thermostatically)|(?:thoughtfulness's)|(?:thoughtlessness)|(?:thoughtlessness's)|(?:thundershower's)|(?:tintinnabulation)|(?:tintinnabulation's)|(?:tintinnabulations)|(?:toastmistresses)|(?:toastmistress's)|(?:tonsillectomies)|(?:tonsillectomy's)|(?:topographically)|(?:tortoiseshell's)|(?:totalitarianism)|(?:totalitarianism's)|(?:traditionalism's)|(?:traditionalist's)|(?:traditionalists)|(?:Transcaucasia's)|(?:transcendence's)|(?:transcendentalism)|(?:transcendentalism's)|(?:transcendentalist)|(?:transcendentalist's)|(?:transcendentalists)|(?:transcendentally)|(?:transcontinental)|(?:transcription's)|(?:transfiguration)|(?:transfiguration's)|(?:transformation's)|(?:transformations)|(?:transgression's)|(?:transistorizing)|(?:transitiveness's)|(?:transliterating)|(?:transliteration)|(?:transliteration's)|(?:transliterations)|(?:transmigration's)|(?:transmittance's)|(?:transmogrification)|(?:transmogrification's)|(?:transmogrifying)|(?:transmutation's)|(?:transnational's)|(?:transpiration's)|(?:transplantation)|(?:transplantation's)|(?:transportation's)|(?:transposition's)|(?:transsexualism's)|(?:transshipment's)|(?:transubstantiation)|(?:transubstantiation's)|(?:Transylvanian's)|(?:treacherousness)|(?:treacherousness's)|(?:tremulousness's)|(?:triangulation's)|(?:tricentennial's)|(?:trigonometrical)|(?:trinitrotoluene)|(?:trinitrotoluene's)|(?:trivialization's)|(?:troubleshooter's)|(?:troubleshooters)|(?:troubleshooting)|(?:troubleshooting's)|(?:trustworthiness)|(?:trustworthiness's)|(?:typographically)|(?:tyrannosauruses)|(?:tyrannosaurus's)|(?:ultraconservative)|(?:ultraconservative's)|(?:ultraconservatives)|(?:unacceptability)|(?:unaccommodating)|(?:unauthenticated)|(?:unavailability's)|(?:unceremoniously)|(?:uncharacteristic)|(?:uncharacteristically)|(?:uncleanliness's)|(?:uncommunicative)|(?:uncomplainingly)|(?:uncomplimentary)|(?:uncomprehending)|(?:uncomprehendingly)|(?:uncompromisingly)|(?:unconditionally)|(?:unconsciousness)|(?:unconsciousness's)|(?:unconstitutional)|(?:unconstitutionality)|(?:unconstitutionality's)|(?:unconstitutionally)|(?:uncontroversial)|(?:unconventionality)|(?:unconventionality's)|(?:unconventionally)|(?:undemonstrative)|(?:undemonstratively)|(?:underachievement)|(?:underachiever's)|(?:underappreciated)|(?:undercarriage's)|(?:underclassman's)|(?:underclothing's)|(?:underdevelopment)|(?:underdevelopment's)|(?:underemployment)|(?:underemployment's)|(?:underestimate's)|(?:underestimating)|(?:underestimation)|(?:underestimation's)|(?:underestimations)|(?:underexposure's)|(?:undergraduate's)|(?:underhandedness)|(?:underhandedness's)|(?:undernourishment)|(?:undernourishment's)|(?:underprivileged)|(?:underproduction)|(?:underproduction's)|(?:underrepresented)|(?:undersecretaries)|(?:undersecretary's)|(?:understandingly)|(?:understanding's)|(?:understatement's)|(?:understatements)|(?:undervaluation's)|(?:undesirability's)|(?:undifferentiated)|(?:undiscriminating)|(?:undistinguished)|(?:unearthliness's)|(?:unexceptionable)|(?:unexceptionably)|(?:unexceptionally)|(?:unexpectedness's)|(?:unfaithfulness's)|(?:unfamiliarity's)|(?:unflappability's)|(?:unfriendliness's)|(?:ungrammatically)|(?:ungratefulness's)|(?:unhealthiness's)|(?:unimaginatively)|(?:unimplementable)|(?:unintentionally)|(?:uninterruptedly)|(?:uninterruptible)|(?:unmentionable's)|(?:unmentionables's)|(?:unnaturalness's)|(?:unobjectionable)|(?:unobtrusiveness)|(?:unobtrusiveness's)|(?:unpleasantness's)|(?:unprecedentedly)|(?:unpredictability)|(?:unpredictability's)|(?:unpreparedness's)|(?:unprepossessing)|(?:unpretentiously)|(?:unprofessionally)|(?:unpronounceable)|(?:unquestioningly)|(?:unrealistically)|(?:unreasonableness)|(?:unreasonableness's)|(?:unreconstructed)|(?:unreliability's)|(?:unrepresentative)|(?:unresponsiveness)|(?:unresponsiveness's)|(?:unrighteousness)|(?:unrighteousness's)|(?:unsatisfactorily)|(?:unscientifically)|(?:unscrupulousness)|(?:unscrupulousness's)|(?:unselfishness's)|(?:unsightliness's)|(?:unsophisticated)|(?:unsportsmanlike)|(?:unsubstantiated)|(?:unsuitability's)|(?:unsympathetically)|(?:untruthfulness's)|(?:unwholesomeness)|(?:unwholesomeness's)|(?:unwillingness's)|(?:unworldliness's)|(?:upperclassman's)|(?:upperclasswoman)|(?:upperclasswomen)|(?:utilitarianism's)|(?:valedictorian's)|(?:valetudinarianism)|(?:valetudinarianism's)|(?:valetudinarian's)|(?:valetudinarians)|(?:vasoconstriction)|(?:vegetarianism's)|(?:ventriloquism's)|(?:ventriloquist's)|(?:venturesomeness)|(?:venturesomeness's)|(?:venturousness's)|(?:verbalization's)|(?:verisimilitude's)|(?:versification's)|(?:vicariousness's)|(?:victimization's)|(?:videocassette's)|(?:videoconferencing)|(?:vindictiveness's)|(?:violoncellist's)|(?:visualization's)|(?:viticulturist's)|(?:vitrification's)|(?:vivaciousness's)|(?:vivisectionist's)|(?:vivisectionists)|(?:vociferousness's)|(?:voicelessness's)|(?:voluminousness's)|(?:voluptuousness's)|(?:voraciousness's)|(?:vulcanization's)|(?:vulgarization's)|(?:vulnerabilities)|(?:vulnerability's)|(?:Walpurgisnacht's)|(?:warmheartedness)|(?:warmheartedness's)|(?:Washingtonian's)|(?:waterboarding's)|(?:waterproofing's)|(?:weatherboarding)|(?:weatherization's)|(?:weatherperson's)|(?:weatherproofing)|(?:weatherstripped)|(?:weatherstripping)|(?:weatherstripping's)|(?:weightlessness's)|(?:weightlifting's)|(?:westernization's)|(?:whatchamacallit)|(?:whatchamacallit's)|(?:whatchamacallits)|(?:whippersnapper's)|(?:whippersnappers)|(?:wholeheartedness)|(?:wholeheartedness's)|(?:wholesomeness's)|(?:Witwatersrand's)|(?:Wollstonecraft's)|(?:wonderfulness's)|(?:woolgathering's)|(?:Worcestershire's)|(?:worthlessness's)|(?:wrongheadedness)|(?:wrongheadedness's)|(?:Yekaterinburg's)|(?:Yoknapatawpha's)|(?:Zoroastrianism's)|(?:Zoroastrianisms)|(?:Zubenelgenubi's)|(?:Zubeneschamali's)")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_30(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("(?:absentmindedness)|(?:absentmindedness's)|(?:abstemiousness's)|(?:abstractedness's)|(?:acceptability's)|(?:acceptableness's)|(?:accessibility's)|(?:acclimatization)|(?:acclimatization's)|(?:accommodatingly)|(?:accommodation's)|(?:accompaniment's)|(?:accomplishment's)|(?:accomplishments)|(?:accountability's)|(?:accouterments's)|(?:accreditation's)|(?:acculturation's)|(?:acetaminophen's)|(?:acknowledgment's)|(?:acknowledgments)|(?:acquaintanceship)|(?:acquaintanceship's)|(?:acquisitiveness)|(?:acquisitiveness's)|(?:acrimoniousness)|(?:acrimoniousness's)|(?:actualization's)|(?:acupuncturist's)|(?:administration's)|(?:administrations)|(?:administratively)|(?:administrator's)|(?:admissibility's)|(?:adventurousness)|(?:adventurousness's)|(?:advertisement's)|(?:aerodynamically)|(?:afforestation's)|(?:agglomeration's)|(?:agglutination's)|(?:aggrandizement's)|(?:aggressiveness's)|(?:agreeableness's)|(?:agriculturalist)|(?:agriculturalist's)|(?:agriculturalists)|(?:agriculturist's)|(?:airworthiness's)|(?:alphabetization)|(?:alphabetization's)|(?:alphabetizations)|(?:alphanumerically)|(?:amateurishness's)|(?:ambassadorship's)|(?:ambassadorships)|(?:ambidexterity's)|(?:ambitiousness's)|(?:Americanization)|(?:Americanization's)|(?:Americanizations)|(?:amniocentesis's)|(?:amorphousness's)|(?:amplification's)|(?:anachronistically)|(?:analogousness's)|(?:Andrianampoinimerina)|(?:Andrianampoinimerina's)|(?:anesthesiologist)|(?:anesthesiologist's)|(?:anesthesiologists)|(?:anesthesiology's)|(?:anesthetization)|(?:anesthetization's)|(?:anesthetizations)|(?:animadversion's)|(?:antagonistically)|(?:anthropocentric)|(?:anthropological)|(?:anthropologically)|(?:anthropologist's)|(?:anthropologists)|(?:anthropomorphic)|(?:anthropomorphically)|(?:anthropomorphism)|(?:anthropomorphism's)|(?:anthropomorphize)|(?:anthropomorphous)|(?:antiabortionist)|(?:antiabortionist's)|(?:antiabortionists)|(?:antibacterial's)|(?:anticlimactically)|(?:anticoagulant's)|(?:anticommunism's)|(?:anticommunist's)|(?:antidepressant's)|(?:antidepressants)|(?:antihistamine's)|(?:antilogarithm's)|(?:antiperspirant's)|(?:antiperspirants)|(?:antiquarianism's)|(?:antispasmodic's)|(?:antivivisectionist)|(?:antivivisectionist's)|(?:antivivisectionists)|(?:applicability's)|(?:apportionment's)|(?:apprehensiveness)|(?:apprehensiveness's)|(?:apprenticeship's)|(?:apprenticeships)|(?:appropriateness)|(?:appropriateness's)|(?:appropriation's)|(?:approximation's)|(?:arbitrariness's)|(?:archaeologically)|(?:archaeologist's)|(?:archbishopric's)|(?:architectonics's)|(?:architecturally)|(?:argumentation's)|(?:argumentatively)|(?:argumentativeness)|(?:argumentativeness's)|(?:aristocratically)|(?:arithmetician's)|(?:aromatherapist's)|(?:aromatherapists)|(?:arteriosclerosis)|(?:arteriosclerosis's)|(?:articulateness's)|(?:artificiality's)|(?:ascertainment's)|(?:assassination's)|(?:assemblywoman's)|(?:assertiveness's)|(?:assiduousness's)|(?:astrophysicist's)|(?:astrophysicists)|(?:atherosclerosis)|(?:atherosclerosis's)|(?:atherosclerotic)|(?:atmospherically)|(?:atrioventricular)|(?:atrociousness's)|(?:attainability's)|(?:attentiveness's)|(?:attractiveness's)|(?:audaciousness's)|(?:auspiciousness's)|(?:Australopithecus)|(?:Australopithecus's)|(?:authentication's)|(?:authentications)|(?:authoritarianism)|(?:authoritarianism's)|(?:authoritarian's)|(?:authoritatively)|(?:authoritativeness)|(?:authoritativeness's)|(?:authorization's)|(?:autobiographer's)|(?:autobiographers)|(?:autobiographical)|(?:autobiographically)|(?:autobiographies)|(?:autobiography's)|(?:baccalaureate's)|(?:backscratching's)|(?:bacteriological)|(?:bacteriologist's)|(?:bacteriologists)|(?:bastardization's)|(?:bastardizations)|(?:beatification's)|(?:beautification's)|(?:bibliographer's)|(?:bibliographical)|(?:bibliographically)|(?:bidirectionally)|(?:bigheartedness's)|(?:biodegradability)|(?:biodegradability's)|(?:biotechnological)|(?:biotechnology's)|(?:bipartisanship's)|(?:blamelessness's)|(?:blameworthiness)|(?:blameworthiness's)|(?:bloodlessness's)|(?:bloodthirstiest)|(?:bloodthirstiness)|(?:bloodthirstiness's)|(?:boardinghouse's)|(?:boisterousness's)|(?:bougainvillea's)|(?:bouillabaisse's)|(?:boundlessness's)|(?:bounteousness's)|(?:bountifulness's)|(?:bowdlerization's)|(?:bowdlerizations)|(?:brainchildren's)|(?:brainstorming's)|(?:breathlessness's)|(?:Brobdingnagian's)|(?:brokenheartedly)|(?:brotherliness's)|(?:brutalization's)|(?:bullheadedness's)|(?:bumptiousness's)|(?:bureaucratically)|(?:bureaucratization)|(?:bureaucratization's)|(?:bureaucratizing)|(?:businessperson's)|(?:businesspersons)|(?:businesswoman's)|(?:Butterfingers's)|(?:butterfingers's)|(?:cabinetmaking's)|(?:calcification's)|(?:calligraphist's)|(?:Camelopardalis's)|(?:campanologist's)|(?:cannibalization)|(?:cannibalization's)|(?:cantankerousness)|(?:cantankerousness's)|(?:capaciousness's)|(?:capitalistically)|(?:capitalization's)|(?:capriciousness's)|(?:Carboniferous's)|(?:carcinogenicity)|(?:carcinogenicity's)|(?:cardiopulmonary)|(?:carnivorousness)|(?:carnivorousness's)|(?:catastrophically)|(?:categorization's)|(?:categorizations)|(?:cauterization's)|(?:ceaselessness's)|(?:censoriousness's)|(?:centralization's)|(?:cerebrovascular)|(?:ceremoniousness)|(?:ceremoniousness's)|(?:certification's)|(?:chancellorship's)|(?:Chancellorsville)|(?:Chancellorsville's)|(?:Chandrasekhar's)|(?:changeability's)|(?:changeableness's)|(?:channelization's)|(?:Chappaquiddick's)|(?:characteristically)|(?:characteristic's)|(?:characteristics)|(?:characterization)|(?:characterization's)|(?:characterizations)|(?:charitableness's)|(?:Charlottetown's)|(?:Chateaubriand's)|(?:Chattahoochee's)|(?:chauvinistically)|(?:cheerlessness's)|(?:chemotherapeutic)|(?:chieftainship's)|(?:childlessness's)|(?:chivalrousness's)|(?:chlorofluorocarbon)|(?:chlorofluorocarbon's)|(?:chlorofluorocarbons)|(?:cholecystectomy)|(?:choreographer's)|(?:choreographically)|(?:Christmastide's)|(?:Christmastime's)|(?:chronologically)|(?:chrysanthemum's)|(?:cinematographer)|(?:cinematographer's)|(?:cinematographers)|(?:cinematographic)|(?:cinematography's)|(?:circuitousness's)|(?:circumference's)|(?:circumferential)|(?:circumlocution's)|(?:circumlocutions)|(?:circumnavigated)|(?:circumnavigates)|(?:circumnavigating)|(?:circumnavigation)|(?:circumnavigation's)|(?:circumnavigations)|(?:circumscription)|(?:circumscription's)|(?:circumscriptions)|(?:circumspection's)|(?:circumstantially)|(?:circumvention's)|(?:clarification's)|(?:classification's)|(?:classifications)|(?:claustrophobia's)|(?:clearinghouse's)|(?:climatologist's)|(?:cliometrician's)|(?:collaborationist)|(?:collaboration's)|(?:collaboratively)|(?:collectivization)|(?:collectivization's)|(?:colloquialism's)|(?:colorblindness's)|(?:colorfastness's)|(?:colorlessness's)|(?:combativeness's)|(?:combustibility's)|(?:comfortableness)|(?:comfortableness's)|(?:commemoration's)|(?:commercialism's)|(?:commercialization)|(?:commercialization's)|(?:commercializing)|(?:commiseration's)|(?:commissionaires)|(?:committeewoman's)|(?:commodification)|(?:communicability)|(?:communicability's)|(?:communication's)|(?:companionship's)|(?:comparability's)|(?:compartmentalization)|(?:compartmentalization's)|(?:compartmentalize)|(?:compartmentalized)|(?:compartmentalizes)|(?:compartmentalizing)|(?:compassionately)|(?:compatibility's)|(?:competitiveness)|(?:competitiveness's)|(?:comprehensibility)|(?:comprehensibility's)|(?:comprehension's)|(?:comprehensively)|(?:comprehensiveness)|(?:comprehensiveness's)|(?:comprehensive's)|(?:compulsiveness's)|(?:computationally)|(?:computerization)|(?:computerization's)|(?:concatenation's)|(?:conceitedness's)|(?:concentration's)|(?:conceptualization)|(?:conceptualization's)|(?:conceptualizations)|(?:conceptualizing)|(?:concertmaster's)|(?:concessionaire's)|(?:concessionaires)|(?:conclusiveness's)|(?:concupiscence's)|(?:condescendingly)|(?:condescension's)|(?:conductibility's)|(?:confabulation's)|(?:confectioneries)|(?:confectionery's)|(?:confederation's)|(?:confidentiality)|(?:confidentiality's)|(?:configuration's)|(?:conflagration's)|(?:confraternities)|(?:confraternity's)|(?:confrontational)|(?:confrontation's)|(?:conglomeration's)|(?:conglomerations)|(?:congratulation's)|(?:congratulations)|(?:congregationalism)|(?:congregationalism's)|(?:Congregationalist)|(?:congregationalist)|(?:Congregationalist's)|(?:Congregationalists)|(?:congregationalist's)|(?:congregationalists)|(?:congressperson's)|(?:congresspersons)|(?:congresswoman's)|(?:conjunctivitis's)|(?:consanguinity's)|(?:conscientiously)|(?:conscientiousness)|(?:conscientiousness's)|(?:consciousnesses)|(?:consciousness's)|(?:consequentially)|(?:conservationism)|(?:conservationism's)|(?:conservationist)|(?:conservationist's)|(?:conservationists)|(?:considerateness)|(?:considerateness's)|(?:consideration's)|(?:consolidation's)|(?:conspicuousness)|(?:conspicuousness's)|(?:conspiratorially)|(?:Constantinople's)|(?:constellation's)|(?:consternation's)|(?:constitutionalism)|(?:constitutionality)|(?:constitutionality's)|(?:constitutionally)|(?:constitutional's)|(?:constitutionals)|(?:constructionist)|(?:constructionist's)|(?:constructionists)|(?:constructiveness)|(?:constructiveness's)|(?:consubstantiation)|(?:consubstantiation's)|(?:contagiousness's)|(?:containerization)|(?:containerization's)|(?:contamination's)|(?:contemplation's)|(?:contemplatively)|(?:contemplative's)|(?:contemporaneity)|(?:contemporaneity's)|(?:contemporaneous)|(?:contemporaneously)|(?:contemptuousness)|(?:contemptuousness's)|(?:contentedness's)|(?:contentiousness)|(?:contentiousness's)|(?:contextualization)|(?:contextualizing)|(?:contortionist's)|(?:contraception's)|(?:contraceptive's)|(?:contradiction's)|(?:contradistinction)|(?:contradistinction's)|(?:contradistinctions)|(?:contraindicated)|(?:contraindicates)|(?:contraindicating)|(?:contraindication)|(?:contraindication's)|(?:contraindications)|(?:contravention's)|(?:controversially)|(?:convalescence's)|(?:conventionality)|(?:conventionality's)|(?:conventionalize)|(?:conventionalized)|(?:conventionalizes)|(?:conventionalizing)|(?:conversationalist)|(?:conversationalist's)|(?:conversationalists)|(?:conversationally)|(?:convertibility's)|(?:cooperativeness)|(?:cooperativeness's)|(?:correspondence's)|(?:correspondences)|(?:correspondent's)|(?:correspondingly)|(?:corroboration's)|(?:corruptibility's)|(?:cosmetologist's)|(?:cosmopolitanism)|(?:cosmopolitanism's)|(?:councilperson's)|(?:counteraction's)|(?:counterargument)|(?:counterarguments)|(?:counterattacked)|(?:counterattacking)|(?:counterattack's)|(?:counterbalanced)|(?:counterbalance's)|(?:counterbalances)|(?:counterbalancing)|(?:counterclaiming)|(?:counterclockwise)|(?:counterculture's)|(?:countercultures)|(?:counterespionage)|(?:counterespionage's)|(?:counterexamples)|(?:counterfeiter's)|(?:counterinsurgencies)|(?:counterinsurgency)|(?:counterinsurgency's)|(?:counterintelligence)|(?:counterintelligence's)|(?:countermeasure's)|(?:countermeasures)|(?:countermelodies)|(?:counteroffensive)|(?:counteroffensive's)|(?:counteroffensives)|(?:counterpetition)|(?:counterpointing)|(?:counterproductive)|(?:counterrevolution)|(?:counterrevolutionaries)|(?:counterrevolutionary)|(?:counterrevolutionary's)|(?:counterrevolution's)|(?:counterrevolutions)|(?:countersignature)|(?:countersignature's)|(?:countersignatures)|(?:counterstroke's)|(?:counterweight's)|(?:courageousness's)|(?:courteousness's)|(?:craftsmanship's)|(?:creditworthiness)|(?:credulousness's)|(?:criminologist's)|(?:cryptographer's)|(?:crystallization)|(?:crystallization's)|(?:crystallographic)|(?:crystallography)|(?:cumbersomeness's)|(?:curvaceousness's)|(?:custodianship's)|(?:customization's)|(?:Czechoslovakian)|(?:Czechoslovakian's)|(?:Czechoslovakians)|(?:Czechoslovakia's)|(?:daguerreotype's)|(?:daguerreotyping)|(?:dastardliness's)|(?:dauntlessness's)|(?:deceitfulness's)|(?:decentralization)|(?:decentralization's)|(?:deceptiveness's)|(?:declassification)|(?:declassification's)|(?:decolonization's)|(?:decommissioning)|(?:decomposition's)|(?:decompression's)|(?:deconstructionism)|(?:deconstructionist)|(?:deconstructionists)|(?:deconstruction's)|(?:deconstructions)|(?:decontaminating)|(?:decontamination)|(?:decontamination's)|(?:decriminalization)|(?:decriminalization's)|(?:decriminalizing)|(?:defectiveness's)|(?:defenestrations)|(?:defenselessness)|(?:defenselessness's)|(?:defensiveness's)|(?:deforestation's)|(?:dehumanization's)|(?:dehydrogenating)|(?:deliberateness's)|(?:deliciousness's)|(?:deliriousness's)|(?:demagnetization)|(?:demagnetization's)|(?:demilitarization)|(?:demilitarization's)|(?:demobilization's)|(?:democratization)|(?:democratization's)|(?:demographically)|(?:demonetization's)|(?:demonstrability)|(?:demonstration's)|(?:demonstratively)|(?:demonstrativeness)|(?:demonstrativeness's)|(?:demonstrative's)|(?:demoralization's)|(?:demystification)|(?:demystification's)|(?:denationalization)|(?:denationalizing)|(?:denitrification)|(?:deodorization's)|(?:departmentalization)|(?:departmentalization's)|(?:departmentalize)|(?:departmentalized)|(?:departmentalizes)|(?:departmentalizing)|(?:dependability's)|(?:depersonalizing)|(?:depolarization's)|(?:depressurization)|(?:dermatologist's)|(?:desalinization's)|(?:descriptiveness)|(?:descriptiveness's)|(?:desegregation's)|(?:desensitization)|(?:desensitization's)|(?:desertification)|(?:desirableness's)|(?:desperateness's)|(?:dessertspoonful)|(?:dessertspoonfuls)|(?:destabilization)|(?:destabilization's)|(?:destructibility)|(?:destructibility's)|(?:destructiveness)|(?:destructiveness's)|(?:deterioration's)|(?:determination's)|(?:detoxification's)|(?:developmentally)|(?:dexterousness's)|(?:diagnostician's)|(?:diagrammatically)|(?:differentiating)|(?:differentiation)|(?:differentiation's)|(?:digestibility's)|(?:disadvantageous)|(?:disadvantageously)|(?:disaffiliation's)|(?:disagreeableness)|(?:disagreeableness's)|(?:disappearance's)|(?:disappointingly)|(?:disappointment's)|(?:disappointments)|(?:disapprobation's)|(?:disarrangement's)|(?:disassociation's)|(?:disciplinarian's)|(?:disciplinarians)|(?:discoloration's)|(?:discombobulated)|(?:discombobulates)|(?:discombobulating)|(?:discombobulation)|(?:discombobulation's)|(?:disconcertingly)|(?:disconnectedness)|(?:disconnectedness's)|(?:disconnection's)|(?:discontentment's)|(?:discontinuance's)|(?:discontinuances)|(?:discontinuation)|(?:discontinuation's)|(?:discontinuations)|(?:discontinuities)|(?:discontinuity's)|(?:discontinuously)|(?:discountenanced)|(?:discountenances)|(?:discountenancing)|(?:discouragement's)|(?:discouragements)|(?:discrimination's)|(?:discriminator's)|(?:discursiveness's)|(?:disembarkation's)|(?:disembodiment's)|(?:disembowelment's)|(?:disenchantment's)|(?:disenfranchised)|(?:disenfranchisement)|(?:disenfranchisement's)|(?:disenfranchises)|(?:disenfranchising)|(?:disengagement's)|(?:disentanglement)|(?:disentanglement's)|(?:disequilibrium's)|(?:disestablishing)|(?:disestablishment)|(?:disestablishment's)|(?:disfigurement's)|(?:disfranchisement)|(?:disfranchisement's)|(?:disgracefulness)|(?:disgracefulness's)|(?:disgruntlement's)|(?:dishearteningly)|(?:disillusionment)|(?:disillusionment's)|(?:disinclination's)|(?:disinformation's)|(?:disinheritance's)|(?:disintegration's)|(?:disinterestedly)|(?:disinterestedness)|(?:disinterestedness's)|(?:disinvestment's)|(?:disjointedness's)|(?:dismantlement's)|(?:dismemberment's)|(?:disorderliness's)|(?:disorganization)|(?:disorganization's)|(?:disorientation's)|(?:disparagement's)|(?:dispassionately)|(?:dispossession's)|(?:disproportional)|(?:disproportionate)|(?:disproportionately)|(?:disproportion's)|(?:disqualification)|(?:disqualification's)|(?:disqualifications)|(?:disrespectfully)|(?:dissatisfaction)|(?:dissatisfaction's)|(?:dissemination's)|(?:dissimilarities)|(?:dissimilarity's)|(?:dissimilitude's)|(?:dissimulation's)|(?:dissoluteness's)|(?:distastefulness)|(?:distastefulness's)|(?:distinctiveness)|(?:distinctiveness's)|(?:distinguishable)|(?:distributorship)|(?:distributorships)|(?:diversification)|(?:diversification's)|(?:diverticulitis's)|(?:Dnepropetrovsk's)|(?:documentation's)|(?:domestication's)|(?:downheartedness)|(?:downheartedness's)|(?:draftsmanship's)|(?:dramatization's)|(?:ecclesiastically)|(?:educationalists)|(?:effectiveness's)|(?:effervescence's)|(?:efflorescence's)|(?:effortlessness's)|(?:egalitarianism's)|(?:egocentricity's)|(?:egregiousness's)|(?:elaborateness's)|(?:electrification)|(?:electrification's)|(?:electrocardiogram)|(?:electrocardiogram's)|(?:electrocardiograms)|(?:electrocardiograph)|(?:electrocardiograph's)|(?:electrocardiographs)|(?:electrocardiography)|(?:electrocardiography's)|(?:electrocution's)|(?:electrodynamics)|(?:electroencephalogram)|(?:electroencephalogram's)|(?:electroencephalograms)|(?:electroencephalograph)|(?:electroencephalographic)|(?:electroencephalograph's)|(?:electroencephalographs)|(?:electroencephalography)|(?:electroencephalography's)|(?:electrologist's)|(?:electromagnetic)|(?:electromagnetically)|(?:electromagnetism)|(?:electromagnetism's)|(?:electromagnet's)|(?:electrostatics's)|(?:elephantiasis's)|(?:embarrassment's)|(?:embellishment's)|(?:emulsification's)|(?:encapsulation's)|(?:encouragement's)|(?:endocrinologist)|(?:endocrinologist's)|(?:endocrinologists)|(?:endocrinology's)|(?:enfranchisement)|(?:enfranchisement's)|(?:enlightenment's)|(?:entertainment's)|(?:enthusiastically)|(?:entrepreneurial)|(?:entrepreneurship)|(?:environmentalism)|(?:environmentalism's)|(?:environmentalist)|(?:environmentalist's)|(?:environmentalists)|(?:environmentally)|(?:epidemiological)|(?:epidemiologist's)|(?:epidemiologists)|(?:epistemological)|(?:equestrianism's)|(?:equivocalness's)|(?:establishment's)|(?:ethnocentrism's)|(?:ethnographically)|(?:euphemistically)|(?:evangelicalism's)|(?:exclusiveness's)|(?:excommunicating)|(?:excommunication)|(?:excommunication's)|(?:excommunications)|(?:excursiveness's)|(?:exemplification)|(?:exemplification's)|(?:exemplifications)|(?:exhaustiveness's)|(?:exhibitionism's)|(?:exhibitionist's)|(?:existentialism's)|(?:existentialist's)|(?:existentialists)|(?:expansiveness's)|(?:expectoration's)|(?:expeditiousness)|(?:expeditiousness's)|(?:expensiveness's)|(?:experimentation)|(?:experimentation's)|(?:explosiveness's)|(?:expostulation's)|(?:expressionism's)|(?:expressionistic)|(?:expressionist's)|(?:expressionlessly)|(?:expressiveness's)|(?:expropriation's)|(?:exquisiteness's)|(?:extemporaneously)|(?:extemporaneousness)|(?:extemporaneousness's)|(?:extemporization)|(?:extemporization's)|(?:extensiveness's)|(?:extermination's)|(?:externalization)|(?:externalization's)|(?:externalizations)|(?:extracurricular)|(?:extraordinarily)|(?:extrapolation's)|(?:extraterrestrial)|(?:extraterrestrial's)|(?:extraterrestrials)|(?:extraterritorial)|(?:extraterritoriality)|(?:extraterritoriality's)|(?:facetiousness's)|(?:faithlessness's)|(?:falsification's)|(?:familiarization)|(?:familiarization's)|(?:farsightedness's)|(?:fastidiousness's)|(?:faultlessness's)|(?:featherbedding's)|(?:featherweight's)|(?:federalization's)|(?:ferociousness's)|(?:fertilization's)|(?:fictionalization)|(?:fictionalization's)|(?:fictionalizations)|(?:Finnbogadottir's)|(?:flibbertigibbet)|(?:flibbertigibbet's)|(?:flibbertigibbets)|(?:flirtatiousness)|(?:flirtatiousness's)|(?:foolhardiness's)|(?:foreknowledge's)|(?:foresightedness)|(?:foresightedness's)|(?:forgetfulness's)|(?:formalization's)|(?:forthrightness's)|(?:fortification's)|(?:fortuitousness's)|(?:fortuneteller's)|(?:fortunetelling's)|(?:fossilization's)|(?:fractiousness's)|(?:fragmentation's)|(?:fraternization's)|(?:frightfulness's)|(?:frivolousness's)|(?:fruitlessness's)|(?:functionalities)|(?:fundamentalism's)|(?:fundamentalist's)|(?:fundamentalists)|(?:galvanization's)|(?:garrulousness's)|(?:gastroenteritis)|(?:gastroenteritis's)|(?:Gastroenterology)|(?:gastrointestinal)|(?:gastronomically)|(?:generalissimo's)|(?:generalization's)|(?:generalizations)|(?:gentrification's)|(?:gerontologist's)|(?:gerrymandering's)|(?:gesticulation's)|(?:Gewurztraminer's)|(?:glamorization's)|(?:globalization's)|(?:glorification's)|(?:gracelessness's)|(?:grandchildren's)|(?:granddaughter's)|(?:grandiloquence's)|(?:grantsmanship's)|(?:gratification's)|(?:gratuitousness's)|(?:gregariousness's)|(?:grotesqueness's)|(?:groundbreaking's)|(?:groundbreakings)|(?:guilelessness's)|(?:hairsplitting's)|(?:halfheartedness)|(?:halfheartedness's)|(?:hallucination's)|(?:hallucinogenic's)|(?:hallucinogenics)|(?:haphazardness's)|(?:hardheadedness's)|(?:hardheartedness)|(?:hardheartedness's)|(?:harmoniousness's)|(?:harmonization's)|(?:harpsichordist's)|(?:harpsichordists)|(?:healthfulness's)|(?:heartlessness's)|(?:heartsickness's)|(?:Hellenization's)|(?:hermaphrodite's)|(?:Hermaphroditus's)|(?:herpetologist's)|(?:heterogeneity's)|(?:heterogeneously)|(?:heterosexuality)|(?:heterosexuality's)|(?:highhandedness's)|(?:hilariousness's)|(?:historiographer)|(?:historiographer's)|(?:historiographers)|(?:historiography's)|(?:homeschooling's)|(?:homogenization's)|(?:homosexuality's)|(?:honorableness's)|(?:horticulturalist)|(?:horticulturalists)|(?:horticulturist's)|(?:horticulturists)|(?:hospitalization)|(?:hospitalization's)|(?:hospitalizations)|(?:hotheadedness's)|(?:housebreaking's)|(?:housecleaning's)|(?:housemistresses)|(?:Huitzilopotchli)|(?:Huitzilopotchli's)|(?:humanitarianism)|(?:humanitarianism's)|(?:humidification's)|(?:humorlessness's)|(?:hundredweight's)|(?:hybridization's)|(?:hydrocephalus's)|(?:hydrodynamics's)|(?:hydroelectrically)|(?:hydroelectricity)|(?:hydroelectricity's)|(?:hydrogenation's)|(?:hyperactivity's)|(?:hypercritically)|(?:hyperglycemia's)|(?:hyperparathyroidism)|(?:hypersensitiveness)|(?:hypersensitiveness's)|(?:hypersensitivities)|(?:hypersensitivity)|(?:hypersensitivity's)|(?:hyperthyroidism)|(?:hyperthyroidism's)|(?:hyperventilated)|(?:hyperventilates)|(?:hyperventilating)|(?:hyperventilation)|(?:hyperventilation's)|(?:hypnotherapists)|(?:hypochondriac's)|(?:hypothyroidism's)|(?:ichthyologist's)|(?:identification's)|(?:identifications)|(?:idiosyncratically)|(?:illustriousness)|(?:illustriousness's)|(?:imitativeness's)|(?:immaculateness's)|(?:immateriality's)|(?:immaterialness's)|(?:immediateness's)|(?:immobilization's)|(?:immunodeficiency)|(?:immunodeficiency's)|(?:immunodeficient)|(?:immunoglobulins)|(?:impassibility's)|(?:impassiveness's)|(?:impeccability's)|(?:impecuniousness)|(?:impecuniousness's)|(?:impenetrability)|(?:impenetrability's)|(?:imperceptibility)|(?:imperceptibility's)|(?:imperfectness's)|(?:imperialistically)|(?:imperiousness's)|(?:impermeability's)|(?:impersonation's)|(?:imperturbability)|(?:imperturbability's)|(?:impetuousness's)|(?:implacability's)|(?:implausibilities)|(?:implausibility's)|(?:implementation's)|(?:implementations)|(?:impossibilities)|(?:impossibility's)|(?:impoverishment's)|(?:impracticability)|(?:impracticality's)|(?:impreciseness's)|(?:impregnability's)|(?:impressibility's)|(?:impressionability)|(?:impressionability's)|(?:impressionism's)|(?:impressionistic)|(?:impressionist's)|(?:impressiveness's)|(?:improbabilities)|(?:improbability's)|(?:improvisational)|(?:improvisation's)|(?:impulsiveness's)|(?:inaccessibility)|(?:inaccessibility's)|(?:inadmissibility)|(?:inadmissibility's)|(?:inadvisability's)|(?:inalienability's)|(?:inanimateness's)|(?:inappropriately)|(?:inappropriateness)|(?:inappropriateness's)|(?:inarticulateness)|(?:inarticulateness's)|(?:inattentiveness)|(?:inattentiveness's)|(?:incandescence's)|(?:incarceration's)|(?:incestuousness's)|(?:inclusiveness's)|(?:incommensurately)|(?:incompatibilities)|(?:incompatibility)|(?:incompatibility's)|(?:incompleteness's)|(?:incomprehensibility)|(?:incomprehensibility's)|(?:incomprehensible)|(?:incomprehensibly)|(?:incomprehension)|(?:incomprehension's)|(?:inconceivability)|(?:inconceivability's)|(?:inconclusiveness)|(?:inconclusiveness's)|(?:incongruousness)|(?:incongruousness's)|(?:inconsequential)|(?:inconsequentially)|(?:inconsiderately)|(?:inconsiderateness)|(?:inconsiderateness's)|(?:inconsideration)|(?:inconsideration's)|(?:inconsistencies)|(?:inconsistency's)|(?:inconspicuously)|(?:inconspicuousness)|(?:inconspicuousness's)|(?:incontestability)|(?:incontestability's)|(?:incontrovertible)|(?:incontrovertibly)|(?:inconvenience's)|(?:inconveniencing)|(?:incorporation's)|(?:incorrectness's)|(?:incorrigibility)|(?:incorrigibility's)|(?:incorruptibility)|(?:incorruptibility's)|(?:incredibility's)|(?:incrementalist's)|(?:incrementalists)|(?:incrimination's)|(?:indecisiveness's)|(?:indefiniteness's)|(?:indemnification)|(?:indemnification's)|(?:indemnifications)|(?:indestructibility)|(?:indestructibility's)|(?:indeterminacy's)|(?:indeterminately)|(?:indiscriminately)|(?:indispensability)|(?:indispensability's)|(?:indispensable's)|(?:indisposition's)|(?:indissolubility)|(?:indistinctness's)|(?:indistinguishable)|(?:indistinguishably)|(?:individualism's)|(?:individualistic)|(?:individualistically)|(?:individualist's)|(?:individuality's)|(?:individualization)|(?:individualization's)|(?:individualizing)|(?:individuation's)|(?:indivisibility's)|(?:indoctrination's)|(?:industrialism's)|(?:industrialist's)|(?:industrialization)|(?:industrialization's)|(?:industrializing)|(?:industriousness)|(?:industriousness's)|(?:ineffectiveness)|(?:ineffectiveness's)|(?:ineligibility's)|(?:inevitability's)|(?:inexpensiveness)|(?:inexpensiveness's)|(?:inextinguishable)|(?:infallibility's)|(?:infectiousness's)|(?:infinitesimally)|(?:infinitesimal's)|(?:inflammability's)|(?:inflexibility's)|(?:inflorescence's)|(?:informativeness)|(?:informativeness's)|(?:infrastructural)|(?:infrastructure's)|(?:infrastructures)|(?:ingeniousness's)|(?:ingenuousness's)|(?:injudiciousness)|(?:injudiciousness's)|(?:innocuousness's)|(?:inoffensiveness)|(?:inoffensiveness's)|(?:inquisitiveness)|(?:inquisitiveness's)|(?:insatiability's)|(?:inscrutability's)|(?:inscrutableness)|(?:inscrutableness's)|(?:insensibility's)|(?:insensitivity's)|(?:inseparability's)|(?:insidiousness's)|(?:insignificance's)|(?:insignificantly)|(?:instantaneously)|(?:institutionalization)|(?:institutionalization's)|(?:institutionalize)|(?:institutionalized)|(?:institutionalizes)|(?:institutionalizing)|(?:institutionally)|(?:instrumentalist)|(?:instrumentalist's)|(?:instrumentalists)|(?:instrumentality)|(?:instrumentality's)|(?:instrumentation)|(?:instrumentation's)|(?:insubordination)|(?:insubordination's)|(?:insubstantially)|(?:insufficiency's)|(?:insurrectionist)|(?:insurrectionist's)|(?:insurrectionists)|(?:intangibility's)|(?:intellectualism)|(?:intellectualism's)|(?:intellectualize)|(?:intellectualized)|(?:intellectualizes)|(?:intellectualizing)|(?:intelligentsia's)|(?:intelligibility)|(?:intelligibility's)|(?:intensification)|(?:intensification's)|(?:intensiveness's)|(?:interchangeability)|(?:interchangeable)|(?:interchangeably)|(?:intercollegiate)|(?:intercommunicate)|(?:intercommunicated)|(?:intercommunicates)|(?:intercommunicating)|(?:intercommunication)|(?:intercommunication's)|(?:interconnecting)|(?:interconnection)|(?:interconnection's)|(?:interconnections)|(?:intercontinental)|(?:interdenominational)|(?:interdepartmental)|(?:interdependence)|(?:interdependence's)|(?:interdependently)|(?:interdisciplinary)|(?:intergovernmental)|(?:intermarriage's)|(?:internalization)|(?:internalization's)|(?:Internationale's)|(?:internationalism)|(?:internationalism's)|(?:internationalist)|(?:internationalist's)|(?:internationalists)|(?:internationalization)|(?:internationalize)|(?:internationalized)|(?:internationalizes)|(?:internationalizing)|(?:internationally)|(?:international's)|(?:interpenetrated)|(?:interpenetrates)|(?:interpenetrating)|(?:interpenetration)|(?:interpolation's)|(?:interposition's)|(?:interpretation's)|(?:interpretations)|(?:interrelation's)|(?:interrelationship)|(?:interrelationship's)|(?:interrelationships)|(?:interrogation's)|(?:interrogatively)|(?:interrogative's)|(?:interrogatories)|(?:interrogatory's)|(?:interscholastic)|(?:interspersion's)|(?:interventionism)|(?:interventionism's)|(?:interventionist)|(?:interventionist's)|(?:interventionists)|(?:intractability's)|(?:intransigence's)|(?:introspection's)|(?:introspectively)|(?:intrusiveness's)|(?:intuitiveness's)|(?:invariability's)|(?:inventiveness's)|(?:investigation's)|(?:invidiousness's)|(?:invincibility's)|(?:inviolability's)|(?:involuntariness)|(?:involuntariness's)|(?:invulnerability)|(?:invulnerability's)|(?:irrationality's)|(?:irreconcilability)|(?:irreconcilability's)|(?:irresoluteness's)|(?:irresponsibility)|(?:irresponsibility's)|(?:italicization's)|(?:jollification's)|(?:judiciousness's)|(?:jurisprudence's)|(?:justification's)|(?:juxtaposition's)|(?:kaffeeklatsches)|(?:kaffeeklatsch's)|(?:kaleidoscopically)|(?:kindergartner's)|(?:kindheartedness)|(?:kindheartedness's)|(?:Knickerbocker's)|(?:knickerbockers's)|(?:laboriousness's)|(?:lackadaisically)|(?:lasciviousness's)|(?:latitudinarian's)|(?:latitudinarians)|(?:laughingstock's)|(?:lecherousness's)|(?:legitimization's)|(?:leisureliness's)|(?:levelheadedness)|(?:levelheadedness's)|(?:lexicographer's)|(?:lexicographical)|(?:liberalization's)|(?:liberalizations)|(?:licentiousness's)|(?:Liebfraumilch's)|(?:Liechtensteiner)|(?:Liechtensteiner's)|(?:Liechtensteiners)|(?:Liechtenstein's)|(?:lightheartedness)|(?:lightheartedness's)|(?:limitlessness's)|(?:lithographically)|(?:litigiousness's)|(?:loathsomeness's)|(?:loquaciousness's)|(?:lucrativeness's)|(?:ludicrousness's)|(?:lugubriousness's)|(?:luxuriousness's)|(?:Machiavellian's)|(?:macroeconomics's)|(?:magnetization's)|(?:magnification's)|(?:magniloquence's)|(?:maintainability)|(?:majoritarianism)|(?:maladjustment's)|(?:maladministration)|(?:maladroitness's)|(?:maliciousness's)|(?:manageability's)|(?:maneuverability)|(?:maneuverability's)|(?:manifestation's)|(?:manufacturing's)|(?:marginalization)|(?:marginalization's)|(?:marketability's)|(?:marriageability)|(?:marriageability's)|(?:masochistically)|(?:Massachusetts's)|(?:materialistically)|(?:materialization)|(?:materialization's)|(?:mathematician's)|(?:matriculation's)|(?:meaningfulness's)|(?:meaninglessness)|(?:meaninglessness's)|(?:mechanistically)|(?:mechanization's)|(?:Mediterranean's)|(?:mellifluousness)|(?:mellifluousness's)|(?:melodiousness's)|(?:melodramatically)|(?:melodramatics's)|(?:Mephistopheles's)|(?:merchandising's)|(?:mercilessness's)|(?:Mercurochrome's)|(?:meretriciousness)|(?:meretriciousness's)|(?:meritoriousness)|(?:meritoriousness's)|(?:Messerschmidt's)|(?:metamorphosis's)|(?:metempsychosis's)|(?:meteorologist's)|(?:methamphetamine)|(?:methamphetamine's)|(?:methodicalness's)|(?:methodologically)|(?:meticulousness's)|(?:microaggression)|(?:microaggression's)|(?:microaggressions)|(?:microbiological)|(?:microbiologist's)|(?:microbiologists)|(?:microcomputer's)|(?:microeconomics's)|(?:microelectronic)|(?:microelectronics)|(?:microelectronics's)|(?:micromanagement)|(?:micromanagement's)|(?:micrometeorite's)|(?:micrometeorites)|(?:microorganism's)|(?:microprocessor's)|(?:microprocessors)|(?:microscopically)|(?:militarization's)|(?:millionairesses)|(?:miniaturization)|(?:miniaturization's)|(?:misanthropically)|(?:misanthropist's)|(?:misapplication's)|(?:misapplications)|(?:misapprehending)|(?:misapprehension)|(?:misapprehension's)|(?:misapprehensions)|(?:misappropriated)|(?:misappropriates)|(?:misappropriating)|(?:misappropriation)|(?:misappropriation's)|(?:misappropriations)|(?:miscalculation's)|(?:miscalculations)|(?:miscegenation's)|(?:miscellaneously)|(?:mischievousness)|(?:mischievousness's)|(?:miscommunication)|(?:miscommunications)|(?:misconception's)|(?:misconstruction)|(?:misconstruction's)|(?:misconstructions)|(?:miserableness's)|(?:misgovernment's)|(?:misinformation's)|(?:misinterpretation)|(?:misinterpretation's)|(?:misinterpretations)|(?:misinterpreting)|(?:mismanagement's)|(?:mispronunciation)|(?:mispronunciation's)|(?:mispronunciations)|(?:misrepresentation)|(?:misrepresentation's)|(?:misrepresentations)|(?:misrepresenting)|(?:Mississippian's)|(?:misunderstanding)|(?:misunderstanding's)|(?:misunderstandings)|(?:modernization's)|(?:Mohammedanism's)|(?:mollification's)|(?:momentariness's)|(?:momentousness's)|(?:monocotyledonous)|(?:monocotyledon's)|(?:mononucleosis's)|(?:monopolization's)|(?:monotonousness's)|(?:monounsaturated)|(?:mortification's)|(?:motionlessness's)|(?:mountaineering's)|(?:Muhammadanism's)|(?:multiculturalism)|(?:multiculturalism's)|(?:multidimensional)|(?:multidisciplinary)|(?:multifariousness)|(?:multifariousness's)|(?:multilingualism)|(?:multilingualism's)|(?:multimillionaire)|(?:multimillionaire's)|(?:multimillionaires)|(?:multinational's)|(?:multiplication's)|(?:multiplications)|(?:multiprocessing)|(?:multiprocessor's)|(?:multiprocessors)|(?:mummification's)|(?:mysteriousness's)|(?:mystification's)|(?:nanotechnologies)|(?:nanotechnology's)|(?:narcotization's)|(?:nationalistically)|(?:nationalization)|(?:nationalization's)|(?:nationalizations)|(?:naturalization's)|(?:nearsightedness)|(?:nearsightedness's)|(?:Nebuchadnezzar's)|(?:nefariousness's)|(?:neglectfulness's)|(?:negotiability's)|(?:neighborliness's)|(?:neoclassicism's)|(?:neocolonialism's)|(?:neocolonialist's)|(?:neocolonialists)|(?:neoconservative)|(?:neoconservative's)|(?:neoconservatives)|(?:nervelessness's)|(?:Netzahualcoyotl)|(?:Netzahualcoyotl's)|(?:neurotransmitter)|(?:neurotransmitter's)|(?:neurotransmitters)|(?:neutralization's)|(?:newspaperwoman's)|(?:newsworthiness's)|(?:niggardliness's)|(?:nitrification's)|(?:nitrocellulose's)|(?:nitroglycerin's)|(?:noiselessness's)|(?:nonacceptance's)|(?:nonadministrative)|(?:nonaggression's)|(?:nonappearance's)|(?:nonattendance's)|(?:nonavailability)|(?:nonavailability's)|(?:nonbelligerent's)|(?:nonbelligerents)|(?:noncommercial's)|(?:noncommunicable)|(?:noncompliance's)|(?:noncomprehending)|(?:nonconformist's)|(?:nonconformity's)|(?:nonconstructive)|(?:noncontributing)|(?:noncontributory)|(?:noncontroversial)|(?:noncooperation's)|(?:nondeductible's)|(?:nondenominational)|(?:nondepartmental)|(?:nondepreciating)|(?:nondisciplinary)|(?:nondisclosure's)|(?:nondiscrimination)|(?:nondiscrimination's)|(?:nondiscriminatory)|(?:nonequivalent's)|(?:nonexchangeable)|(?:nongovernmental)|(?:noninflammatory)|(?:noninflationary)|(?:nonintellectual)|(?:nonintellectual's)|(?:nonintellectuals)|(?:noninterchangeable)|(?:noninterference)|(?:noninterference's)|(?:nonintervention)|(?:nonintervention's)|(?:nonintoxicating)|(?:nonobservance's)|(?:nonoccupational)|(?:nonparticipant's)|(?:nonparticipants)|(?:nonparticipating)|(?:nonperformance's)|(?:nonprescription)|(?:nonprofessional)|(?:nonprofessional's)|(?:nonprofessionals)|(?:nonproliferation)|(?:nonproliferation's)|(?:nonreciprocal's)|(?:nonreciprocating)|(?:nonrecognition's)|(?:nonrepresentational)|(?:nonresistance's)|(?:nonreturnable's)|(?:nonspecialist's)|(?:nonspecializing)|(?:nonsympathizer's)|(?:nontransferable)|(?:normalization's)|(?:noteworthiness's)|(?:notwithstanding)|(?:nullification's)|(?:nutritiousness's)|(?:objectification)|(?:objectiveness's)|(?:obliviousness's)|(?:obnoxiousness's)|(?:obsequiousness's)|(?:obsessiveness's)|(?:obstreperousness)|(?:obstreperousness's)|(?:obstructionism's)|(?:obstructionist's)|(?:obstructionists)|(?:obstructiveness)|(?:obstructiveness's)|(?:obtrusiveness's)|(?:oceanographer's)|(?:offensiveness's)|(?:offhandedness's)|(?:officiousness's)|(?:oleomargarine's)|(?:oligonucleotide)|(?:oligonucleotides)|(?:omnivorousness's)|(?:openhandedness's)|(?:ophthalmologist)|(?:ophthalmologist's)|(?:ophthalmologists)|(?:ophthalmology's)|(?:opportunistically)|(?:oppressiveness's)|(?:orchestration's)|(?:organizationally)|(?:ornamentation's)|(?:ornithologist's)|(?:orthographically)|(?:osteoarthritis's)|(?:outlandishness's)|(?:outspokenness's)|(?:overabundance's)|(?:overcapitalized)|(?:overcapitalizes)|(?:overcapitalizing)|(?:overcompensated)|(?:overcompensates)|(?:overcompensating)|(?:overcompensation)|(?:overcompensation's)|(?:overconfidence's)|(?:overconscientious)|(?:overemphasizing)|(?:overenthusiastic)|(?:overestimation's)|(?:overgeneralized)|(?:overgeneralizes)|(?:overgeneralizing)|(?:overindulgence's)|(?:overpopulation's)|(?:overproduction's)|(?:oversensitiveness)|(?:oversensitiveness's)|(?:oversimplification)|(?:oversimplification's)|(?:oversimplifications)|(?:oversimplifying)|(?:overspecialization)|(?:overspecialization's)|(?:overspecialized)|(?:overspecializes)|(?:overspecializing)|(?:overstatement's)|(?:overstimulating)|(?:oversubscribing)|(?:palatalization's)|(?:paleontologist's)|(?:paleontologists)|(?:parallelogram's)|(?:paraphernalia's)|(?:paraprofessional)|(?:paraprofessional's)|(?:paraprofessionals)|(?:parapsychologist)|(?:parapsychologist's)|(?:parapsychologists)|(?:parapsychology's)|(?:parasympathetic)|(?:parasympathetics)|(?:parenthetically)|(?:parliamentarian)|(?:parliamentarian's)|(?:parliamentarians)|(?:parthenogenesis)|(?:parthenogenesis's)|(?:participation's)|(?:particleboard's)|(?:particularities)|(?:particularity's)|(?:particularization)|(?:particularization's)|(?:particularizing)|(?:passionflower's)|(?:pasteurization's)|(?:paterfamiliases)|(?:paterfamilias's)|(?:pedestrianization)|(?:pedestrianizing)|(?:penetrability's)|(?:Pennsylvanian's)|(?:penuriousness's)|(?:perambulation's)|(?:perceptiveness's)|(?:percussionist's)|(?:peregrination's)|(?:perfectibility's)|(?:perfectionism's)|(?:perfectionist's)|(?:permissiveness's)|(?:perniciousness's)|(?:perpendicularity)|(?:perpendicularity's)|(?:perpendicularly)|(?:perpendicular's)|(?:personification)|(?:personification's)|(?:personifications)|(?:perspicaciously)|(?:persuasiveness's)|(?:pervasiveness's)|(?:pessimistically)|(?:petrochemical's)|(?:phantasmagoria's)|(?:phantasmagorias)|(?:phantasmagorical)|(?:pharmaceutical's)|(?:pharmaceuticals)|(?:pharmaceutics's)|(?:pharmacological)|(?:pharmacologist's)|(?:pharmacologists)|(?:pharmacopoeia's)|(?:phenobarbital's)|(?:phenomenological)|(?:philanthropically)|(?:philanthropist's)|(?:philanthropists)|(?:philosophically)|(?:philosophizer's)|(?:phosphodiesterase)|(?:phosphorescence)|(?:phosphorescence's)|(?:phosphorescently)|(?:phosphorylation)|(?:photoelectrically)|(?:photoengraver's)|(?:photoengraving's)|(?:photoengravings)|(?:photofinishing's)|(?:photographically)|(?:photojournalism)|(?:photojournalism's)|(?:photojournalist)|(?:photojournalist's)|(?:photojournalists)|(?:photosynthesis's)|(?:photosynthesize)|(?:photosynthesized)|(?:photosynthesizes)|(?:photosynthesizing)|(?:phototypesetter)|(?:phototypesetting)|(?:physiologically)|(?:physiotherapist)|(?:physiotherapist's)|(?:physiotherapists)|(?:physiotherapy's)|(?:picturesqueness)|(?:picturesqueness's)|(?:pigheadedness's)|(?:plainclothesman)|(?:plainclothesman's)|(?:plainclothesmen)|(?:plenipotentiaries)|(?:plenipotentiary)|(?:plenipotentiary's)|(?:pluralization's)|(?:pointlessness's)|(?:poliomyelitis's)|(?:politicization's)|(?:polymerization's)|(?:polypropylene's)|(?:polyunsaturated)|(?:polyunsaturates)|(?:ponderousness's)|(?:Pontchartrain's)|(?:popularization's)|(?:pornographically)|(?:possessiveness's)|(?:postconsonantal)|(?:postmodernism's)|(?:postmodernist's)|(?:powerlessness's)|(?:practicability's)|(?:praiseworthiness)|(?:praiseworthiness's)|(?:preadolescence's)|(?:preadolescences)|(?:prearrangement's)|(?:precariousness's)|(?:precipitation's)|(?:precociousness's)|(?:preconception's)|(?:preconditioning)|(?:predestination's)|(?:predetermination)|(?:predetermination's)|(?:predeterminer's)|(?:predictability's)|(?:predisposition's)|(?:predispositions)|(?:prefabrication's)|(?:prehistorically)|(?:prekindergarten)|(?:prekindergarten's)|(?:prekindergartens)|(?:premeditation's)|(?:preoccupation's)|(?:preponderance's)|(?:prepositionally)|(?:prepossession's)|(?:prepubescence's)|(?:preregistration)|(?:preregistration's)|(?:Presbyterianism)|(?:Presbyterianism's)|(?:Presbyterianisms)|(?:preservationist)|(?:preservationist's)|(?:preservationists)|(?:pressurization's)|(?:prestidigitation)|(?:prestidigitation's)|(?:presumptuousness)|(?:presumptuousness's)|(?:presupposition's)|(?:presuppositions)|(?:pretentiousness)|(?:pretentiousness's)|(?:preternaturally)|(?:prevarication's)|(?:primitiveness's)|(?:primogeniture's)|(?:privatization's)|(?:prizefighting's)|(?:problematically)|(?:procrastinating)|(?:procrastination)|(?:procrastination's)|(?:procrastinator's)|(?:procrastinators)|(?:productiveness's)|(?:professionalism)|(?:professionalism's)|(?:professionalization)|(?:professionalize)|(?:professionalized)|(?:professionalizes)|(?:professionalizing)|(?:professorship's)|(?:profitability's)|(?:prognosticating)|(?:prognostication)|(?:prognostication's)|(?:prognostications)|(?:prognosticator's)|(?:prognosticators)|(?:progressiveness)|(?:progressiveness's)|(?:prohibitionist's)|(?:prohibitionists)|(?:projectionist's)|(?:proliferation's)|(?:pronouncement's)|(?:pronunciation's)|(?:proportionality)|(?:proportionately)|(?:proprietorially)|(?:proprietorship's)|(?:protectionism's)|(?:protectionist's)|(?:protectiveness's)|(?:Protestantism's)|(?:provincialism's)|(?:provocativeness)|(?:provocativeness's)|(?:pseudoscience's)|(?:psychedelically)|(?:psychoanalysis's)|(?:psychoanalyst's)|(?:psychoanalytical)|(?:psychoanalytically)|(?:psychoanalyzing)|(?:psychologically)|(?:psychoneurosis's)|(?:psychopathology)|(?:psychopharmacology)|(?:psychotherapies)|(?:psychotherapist)|(?:psychotherapist's)|(?:psychotherapists)|(?:psychotherapy's)|(?:pugnaciousness's)|(?:pulchritudinous)|(?:pulverization's)|(?:punctiliousness)|(?:punctiliousness's)|(?:purposefulness's)|(?:purposelessness)|(?:pusillanimity's)|(?:pusillanimously)|(?:quadrilateral's)|(?:quadruplicate's)|(?:quadruplicating)|(?:quadruplication)|(?:quadruplication's)|(?:qualification's)|(?:quantification's)|(?:quarrelsomeness)|(?:quarrelsomeness's)|(?:quartermaster's)|(?:querulousness's)|(?:questionnaire's)|(?:quintessentially)|(?:radicalization's)|(?:radioactivity's)|(?:radiotelegraph's)|(?:radiotelegraphs)|(?:radiotelegraphy)|(?:radiotelegraphy's)|(?:radiotelephone's)|(?:radiotelephones)|(?:radiotherapist's)|(?:radiotherapists)|(?:rambunctiousness)|(?:rambunctiousness's)|(?:randomization's)|(?:rapaciousness's)|(?:rapprochement's)|(?:ratiocination's)|(?:rationalization)|(?:rationalization's)|(?:rationalizations)|(?:reaffirmation's)|(?:reafforestation)|(?:reapplication's)|(?:reappointment's)|(?:reapportionment)|(?:reapportionment's)|(?:rearrangement's)|(?:reasonableness's)|(?:rebelliousness's)|(?:recalcitrance's)|(?:recalculation's)|(?:recapitalization)|(?:recapitulation's)|(?:recapitulations)|(?:receptiveness's)|(?:reciprocation's)|(?:reclassification)|(?:reclassification's)|(?:recolonization's)|(?:recommencement's)|(?:recommendation's)|(?:recommendations)|(?:recommissioning)|(?:reconciliation's)|(?:reconciliations)|(?:reconfiguration)|(?:reconfirmation's)|(?:reconfirmations)|(?:reconnaissance's)|(?:reconnaissances)|(?:reconsecration's)|(?:reconsideration)|(?:reconsideration's)|(?:reconstitution's)|(?:Reconstruction's)|(?:reconstruction's)|(?:reconstructions)|(?:recontaminating)|(?:recrimination's)|(?:recrudescence's)|(?:recrystallizing)|(?:rectification's)|(?:redevelopment's)|(?:redistribution's)|(?:reduplication's)|(?:reestablishment)|(?:reestablishment's)|(?:reexamination's)|(?:reforestation's)|(?:reformulation's)|(?:refrigeration's)|(?:refurbishment's)|(?:regimentation's)|(?:regularization's)|(?:regurgitation's)|(?:rehabilitation's)|(?:reimbursement's)|(?:reincarnation's)|(?:reincorporating)|(?:reincorporation)|(?:reincorporation's)|(?:reinforcement's)|(?:reinstatement's)|(?:reintegration's)|(?:reinterpretation)|(?:reinterpretation's)|(?:reinterpretations)|(?:reintroduction's)|(?:relentlessness's)|(?:religiousness's)|(?:relinquishment's)|(?:remarkableness's)|(?:remorselessness)|(?:remorselessness's)|(?:renegotiation's)|(?:reorganization's)|(?:reorganizations)|(?:reorientation's)|(?:repetitiousness)|(?:repetitiousness's)|(?:repetitiveness's)|(?:rephotographing)|(?:replenishment's)|(?:reprehensibility)|(?:reprehensibility's)|(?:representational)|(?:representation's)|(?:representations)|(?:representative's)|(?:representatives)|(?:republicanism's)|(?:republication's)|(?:repulsiveness's)|(?:resentfulness's)|(?:resourcefulness)|(?:resourcefulness's)|(?:respectability's)|(?:respectfulness's)|(?:responsibilities)|(?:responsibility's)|(?:responsiveness's)|(?:restrengthening)|(?:restrictiveness)|(?:restrictiveness's)|(?:restructuring's)|(?:resuscitation's)|(?:retentiveness's)|(?:retrogression's)|(?:retrospection's)|(?:retrospectively)|(?:retrospective's)|(?:reunification's)|(?:reverberation's)|(?:revitalization's)|(?:revivification's)|(?:revolutionaries)|(?:revolutionary's)|(?:revolutionist's)|(?:revolutionizing)|(?:ridiculousness's)|(?:righteousness's)|(?:ritualistically)|(?:rollerskating's)|(?:Rumpelstiltskin)|(?:Rumpelstiltskin's)|(?:rutherfordium's)|(?:sacrosanctness's)|(?:sadomasochism's)|(?:sadomasochistic)|(?:sadomasochist's)|(?:salaciousness's)|(?:sanctification's)|(?:sanctimoniously)|(?:sanctimoniousness)|(?:sanctimoniousness's)|(?:scandalmonger's)|(?:scarification's)|(?:schizophrenia's)|(?:schizophrenic's)|(?:schoolchildren's)|(?:schoolmistresses)|(?:schoolmistress's)|(?:schoolteacher's)|(?:Schwarzenegger's)|(?:Scientologist's)|(?:scintillation's)|(?:screenwriting's)|(?:scrupulousness's)|(?:scurrilousness's)|(?:seaworthiness's)|(?:secretaryship's)|(?:secretiveness's)|(?:secularization's)|(?:sedimentation's)|(?:seductiveness's)|(?:segregationist's)|(?:segregationists)|(?:seismographer's)|(?:selenographer's)|(?:semiautomatic's)|(?:semiconductor's)|(?:semiprofessional)|(?:semiprofessional's)|(?:semiprofessionals)|(?:semitransparent)|(?:sensationalism's)|(?:sensationalist's)|(?:sensationalists)|(?:sensationalized)|(?:sensationalizes)|(?:sensationalizing)|(?:senselessness's)|(?:sensitiveness's)|(?:sensitization's)|(?:sentimentalism's)|(?:sentimentalist's)|(?:sentimentalists)|(?:sentimentality's)|(?:sentimentalization)|(?:sentimentalization's)|(?:sentimentalized)|(?:sentimentalizes)|(?:sentimentalizing)|(?:septuagenarian's)|(?:septuagenarians)|(?:sequestration's)|(?:serialization's)|(?:serviceability's)|(?:servomechanism's)|(?:servomechanisms)|(?:sesquicentennial)|(?:sesquicentennial's)|(?:sesquicentennials)|(?:Shakespearean's)|(?:shamelessness's)|(?:shapelessness's)|(?:sharpshooting's)|(?:shiftlessness's)|(?:shortsightedness)|(?:shortsightedness's)|(?:Shostakovitch's)|(?:signalization's)|(?:signification's)|(?:simplification's)|(?:simplifications)|(?:skateboarding's)|(?:slaughterhouse's)|(?:slaughterhouses)|(?:sledgehammering)|(?:sleeplessness's)|(?:socialization's)|(?:socioeconomically)|(?:solemnization's)|(?:solicitousness's)|(?:solidification's)|(?:sophistication's)|(?:sorrowfulness's)|(?:soundproofing's)|(?:Souphanouvong's)|(?:specialization's)|(?:specializations)|(?:specification's)|(?:speechlessness's)|(?:sportsmanship's)|(?:sprightliness's)|(?:squeamishness's)|(?:stabilization's)|(?:standardization)|(?:standardization's)|(?:staphylococcus's)|(?:statelessness's)|(?:statesmanship's)|(?:steadfastness's)|(?:steppingstone's)|(?:sterilization's)|(?:stigmatization's)|(?:straightforward)|(?:straightforwardly)|(?:straightforwardness)|(?:straightforwardness's)|(?:straightforwards)|(?:straitjacketing)|(?:strangulation's)|(?:stratification's)|(?:strenuousness's)|(?:streptococcus's)|(?:strikebreaker's)|(?:stultification's)|(?:subconsciousness)|(?:subconsciousness's)|(?:subcontractor's)|(?:submissiveness's)|(?:subordination's)|(?:subprofessional)|(?:subprofessional's)|(?:subprofessionals)|(?:subsidization's)|(?:substantiation's)|(?:substantiations)|(?:subversiveness's)|(?:suggestibility's)|(?:suggestiveness's)|(?:sumptuousness's)|(?:superabundance's)|(?:superabundances)|(?:superannuation's)|(?:superciliousness)|(?:superciliousness's)|(?:supercomputer's)|(?:superconducting)|(?:superconductive)|(?:superconductivity)|(?:superconductivity's)|(?:superconductor's)|(?:superconductors)|(?:supererogation's)|(?:superficiality's)|(?:superfluousness)|(?:superfluousness's)|(?:superimposition)|(?:superimposition's)|(?:superintendence)|(?:superintendence's)|(?:superintendency)|(?:superintendency's)|(?:superintendent's)|(?:superintendents)|(?:supernumeraries)|(?:supernumerary's)|(?:superposition's)|(?:supersaturating)|(?:supersaturation)|(?:supersaturation's)|(?:superscription's)|(?:superstitiously)|(?:superstructure's)|(?:superstructures)|(?:supplementation)|(?:supplementation's)|(?:surrealistically)|(?:surreptitiously)|(?:surreptitiousness)|(?:surreptitiousness's)|(?:susceptibilities)|(?:susceptibility's)|(?:swashbuckling's)|(?:swordsmanship's)|(?:syllabication's)|(?:syllabification)|(?:syllabification's)|(?:symbolization's)|(?:sympathetically)|(?:symptomatically)|(?:synchronization)|(?:synchronization's)|(?:synchronizations)|(?:systematization)|(?:systematization's)|(?:tablespoonful's)|(?:talkativeness's)|(?:tantalization's)|(?:tastelessness's)|(?:tatterdemalion's)|(?:tatterdemalions)|(?:technologically)|(?:telecommunication)|(?:telecommunication's)|(?:telecommunications)|(?:telecommunications's)|(?:telecommuting's)|(?:teleconferenced)|(?:teleconference's)|(?:teleconferences)|(?:teleconferencing)|(?:teleconferencing's)|(?:telegraphically)|(?:telemarketing's)|(?:telephotography)|(?:telephotography's)|(?:teleprocessing's)|(?:teletypewriter's)|(?:teletypewriters)|(?:televangelism's)|(?:televangelist's)|(?:temperamentally)|(?:temperateness's)|(?:tempestuousness)|(?:tempestuousness's)|(?:temporariness's)|(?:tenaciousness's)|(?:tendentiousness)|(?:tendentiousness's)|(?:tenderheartedness)|(?:tenderheartedness's)|(?:tentativeness's)|(?:tercentennial's)|(?:terminologically)|(?:thanklessness's)|(?:theatricality's)|(?:therapeutically)|(?:thermodynamics's)|(?:thermoplastic's)|(?:thermostatically)|(?:thoughtfulness's)|(?:thoughtlessness)|(?:thoughtlessness's)|(?:thundershower's)|(?:tintinnabulation)|(?:tintinnabulation's)|(?:tintinnabulations)|(?:toastmistresses)|(?:toastmistress's)|(?:tonsillectomies)|(?:tonsillectomy's)|(?:topographically)|(?:tortoiseshell's)|(?:totalitarianism)|(?:totalitarianism's)|(?:traditionalism's)|(?:traditionalist's)|(?:traditionalists)|(?:Transcaucasia's)|(?:transcendence's)|(?:transcendentalism)|(?:transcendentalism's)|(?:transcendentalist)|(?:transcendentalist's)|(?:transcendentalists)|(?:transcendentally)|(?:transcontinental)|(?:transcription's)|(?:transfiguration)|(?:transfiguration's)|(?:transformation's)|(?:transformations)|(?:transgression's)|(?:transistorizing)|(?:transitiveness's)|(?:transliterating)|(?:transliteration)|(?:transliteration's)|(?:transliterations)|(?:transmigration's)|(?:transmittance's)|(?:transmogrification)|(?:transmogrification's)|(?:transmogrifying)|(?:transmutation's)|(?:transnational's)|(?:transpiration's)|(?:transplantation)|(?:transplantation's)|(?:transportation's)|(?:transposition's)|(?:transsexualism's)|(?:transshipment's)|(?:transubstantiation)|(?:transubstantiation's)|(?:Transylvanian's)|(?:treacherousness)|(?:treacherousness's)|(?:tremulousness's)|(?:triangulation's)|(?:tricentennial's)|(?:trigonometrical)|(?:trinitrotoluene)|(?:trinitrotoluene's)|(?:trivialization's)|(?:troubleshooter's)|(?:troubleshooters)|(?:troubleshooting)|(?:troubleshooting's)|(?:trustworthiness)|(?:trustworthiness's)|(?:typographically)|(?:tyrannosauruses)|(?:tyrannosaurus's)|(?:ultraconservative)|(?:ultraconservative's)|(?:ultraconservatives)|(?:unacceptability)|(?:unaccommodating)|(?:unauthenticated)|(?:unavailability's)|(?:unceremoniously)|(?:uncharacteristic)|(?:uncharacteristically)|(?:uncleanliness's)|(?:uncommunicative)|(?:uncomplainingly)|(?:uncomplimentary)|(?:uncomprehending)|(?:uncomprehendingly)|(?:uncompromisingly)|(?:unconditionally)|(?:unconsciousness)|(?:unconsciousness's)|(?:unconstitutional)|(?:unconstitutionality)|(?:unconstitutionality's)|(?:unconstitutionally)|(?:uncontroversial)|(?:unconventionality)|(?:unconventionality's)|(?:unconventionally)|(?:undemonstrative)|(?:undemonstratively)|(?:underachievement)|(?:underachiever's)|(?:underappreciated)|(?:undercarriage's)|(?:underclassman's)|(?:underclothing's)|(?:underdevelopment)|(?:underdevelopment's)|(?:underemployment)|(?:underemployment's)|(?:underestimate's)|(?:underestimating)|(?:underestimation)|(?:underestimation's)|(?:underestimations)|(?:underexposure's)|(?:undergraduate's)|(?:underhandedness)|(?:underhandedness's)|(?:undernourishment)|(?:undernourishment's)|(?:underprivileged)|(?:underproduction)|(?:underproduction's)|(?:underrepresented)|(?:undersecretaries)|(?:undersecretary's)|(?:understandingly)|(?:understanding's)|(?:understatement's)|(?:understatements)|(?:undervaluation's)|(?:undesirability's)|(?:undifferentiated)|(?:undiscriminating)|(?:undistinguished)|(?:unearthliness's)|(?:unexceptionable)|(?:unexceptionably)|(?:unexceptionally)|(?:unexpectedness's)|(?:unfaithfulness's)|(?:unfamiliarity's)|(?:unflappability's)|(?:unfriendliness's)|(?:ungrammatically)|(?:ungratefulness's)|(?:unhealthiness's)|(?:unimaginatively)|(?:unimplementable)|(?:unintentionally)|(?:uninterruptedly)|(?:uninterruptible)|(?:unmentionable's)|(?:unmentionables's)|(?:unnaturalness's)|(?:unobjectionable)|(?:unobtrusiveness)|(?:unobtrusiveness's)|(?:unpleasantness's)|(?:unprecedentedly)|(?:unpredictability)|(?:unpredictability's)|(?:unpreparedness's)|(?:unprepossessing)|(?:unpretentiously)|(?:unprofessionally)|(?:unpronounceable)|(?:unquestioningly)|(?:unrealistically)|(?:unreasonableness)|(?:unreasonableness's)|(?:unreconstructed)|(?:unreliability's)|(?:unrepresentative)|(?:unresponsiveness)|(?:unresponsiveness's)|(?:unrighteousness)|(?:unrighteousness's)|(?:unsatisfactorily)|(?:unscientifically)|(?:unscrupulousness)|(?:unscrupulousness's)|(?:unselfishness's)|(?:unsightliness's)|(?:unsophisticated)|(?:unsportsmanlike)|(?:unsubstantiated)|(?:unsuitability's)|(?:unsympathetically)|(?:untruthfulness's)|(?:unwholesomeness)|(?:unwholesomeness's)|(?:unwillingness's)|(?:unworldliness's)|(?:upperclassman's)|(?:upperclasswoman)|(?:upperclasswomen)|(?:utilitarianism's)|(?:valedictorian's)|(?:valetudinarianism)|(?:valetudinarianism's)|(?:valetudinarian's)|(?:valetudinarians)|(?:vasoconstriction)|(?:vegetarianism's)|(?:ventriloquism's)|(?:ventriloquist's)|(?:venturesomeness)|(?:venturesomeness's)|(?:venturousness's)|(?:verbalization's)|(?:verisimilitude's)|(?:versification's)|(?:vicariousness's)|(?:victimization's)|(?:videocassette's)|(?:videoconferencing)|(?:vindictiveness's)|(?:violoncellist's)|(?:visualization's)|(?:viticulturist's)|(?:vitrification's)|(?:vivaciousness's)|(?:vivisectionist's)|(?:vivisectionists)|(?:vociferousness's)|(?:voicelessness's)|(?:voluminousness's)|(?:voluptuousness's)|(?:voraciousness's)|(?:vulcanization's)|(?:vulgarization's)|(?:vulnerabilities)|(?:vulnerability's)|(?:Walpurgisnacht's)|(?:warmheartedness)|(?:warmheartedness's)|(?:Washingtonian's)|(?:waterboarding's)|(?:waterproofing's)|(?:weatherboarding)|(?:weatherization's)|(?:weatherperson's)|(?:weatherproofing)|(?:weatherstripped)|(?:weatherstripping)|(?:weatherstripping's)|(?:weightlessness's)|(?:weightlifting's)|(?:westernization's)|(?:whatchamacallit)|(?:whatchamacallit's)|(?:whatchamacallits)|(?:whippersnapper's)|(?:whippersnappers)|(?:wholeheartedness)|(?:wholeheartedness's)|(?:wholesomeness's)|(?:Witwatersrand's)|(?:Wollstonecraft's)|(?:wonderfulness's)|(?:woolgathering's)|(?:Worcestershire's)|(?:worthlessness's)|(?:wrongheadedness)|(?:wrongheadedness's)|(?:Yekaterinburg's)|(?:Yoknapatawpha's)|(?:Zoroastrianism's)|(?:Zoroastrianisms)|(?:Zubenelgenubi's)|(?:Zubeneschamali's)", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_31(h: &str) -> usize {
    run_bytes(Model::Count, &Case31, h.as_bytes())
}
fn theirs_31(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("(?:(?i)\\b(p8e-[a-z0-9-]{32})(?:[^a-z0-9-]|$))|(?:\\bage1[0-9a-z]{58}\\b)|(?:\\bAGE-SECRET-KEY-1[0-9A-Z]{58}\\b)|(?:(?i)artifactory.{0,50}\\b([a-z0-9]{73})\\b)|(?:\\b((?:A3T[A-Z0-9]|AKIA|AGPA|AIDA|AROA|AIPA|ANPA|ANVA|ASIA)[A-Z0-9]{16})\\b)|(?:(?i)\\baws_?(?:secret)?_?(?:access)?_?(?:key)?[\"'']?\\s{0,30}(?::|=>|=)\\s{0,30}[\"'']?([a-z0-9/+=]{40})\\b)|(?:(?i)aws_?(?:account)_?(?:id)?[\"''`]?\\s{0,30}(?::|=>|=)\\s{0,30}[\"''`]?([0-9]{4}-?[0-9]{4}-?[0-9]{4}))|(?:(?i)(?:aws.?session|aws.?session.?token|aws.?token)[\"''`]?\\s{0,30}(?::|=>|=)\\s{0,30}[\"''`]?([a-z0-9/+=]{16,200})[^a-z0-9/+=])|(?:(?i)amzn\\.mws\\.([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}))|(?:(?i)(?:AccountName|SharedAccessKeyName|SharedSecretIssuer)\\s*=\\s*([^;]{1,80})\\s*;\\s*.{0,10}\\s*(?:AccountKey|SharedAccessKey|SharedSecretValue)\\s*=\\s*([^;]{1,100})(?:;|$))|(?:(https://[a-zA-Z0-9-]+\\.azconfig\\.io);Id=(.{4}-.{2}-.{2}:[a-zA-Z0-9+/]{18,22});Secret=([a-zA-Z0-9+/]{36,50}=))|(?:(?i)codeclima.{0,50}\\b([a-f0-9]{64})\\b)|(?:\\bcio[a-zA-Z0-9]{32}\\b)|(?:(?i)\\b(doo_v1_[a-f0-9]{64})\\b)|(?:(?i)\\b(dop_v1_[a-f0-9]{64})\\b)|(?:(?i)\\b(dor_v1_[a-f0-9]{64})\\b)|(?:\\b(dt0[a-zA-Z]{1}[0-9]{2}\\.[A-Z0-9]{24}\\.[A-Z0-9]{64})\\b)|(?:(?i)\\b(?:facebook|fb).?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{32})\\b)|(?:\\b(EAACEdEose0cBA[a-zA-Z0-9]+)\\b)|(?:(?i)figma.{0,20}\\b([0-9a-f]{4}-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\\b)|(?:(?i)secret.{0,20}\\b([0-9a-z]{32,64})\\b)|(?:(?i)(?:api_key|apikey|access_key|accesskey).{0,3}[ \\t]*(?::|=|:=|=>|,|'|\")[ \\t]*.{0,3}\\b([0-9a-z][0-9a-z\\-._/+]{30,62}[0-9a-z])\\b)|(?:(?:username|USERNAME|user|USER)[ \\t]*=[ \\t]*[\"']([a-zA-Z0-9.@_\\-+]{3,30})[\"']\\s*[,;]?\\s*(?:\\s*(?:\\#|//)[^\\n\\r]*[\\n\\r])*(?:password|pass|PASSWORD|PASS)[ \\t]*=[ \\t]*[\"']([^\"']{5,30})[\"'])|(?:(?:username|USERNAME|user|USER)[ \\t]*=[ \\t]*([a-zA-Z0-9.@_\\-+]{3,30})\\s*;?\\s*(?:\\s*(?:\\#|//)[^\\n\\r]*[\\n\\r])*(?:password|pass|PASSWORD|PASS)[ \\t]*=[ \\t]*(\\S{5,30})(?:\\s|$))|(?:\\b(ghp_[a-zA-Z0-9]{36})\\b)|(?:\\b(gho_[a-zA-Z0-9]{36})\\b)|(?:\\b((?:ghu|ghs)_[a-zA-Z0-9]{36})\\b)|(?:\\b(ghr_[a-zA-Z0-9]{76})\\b)|(?:(?i)(?:github).?(?:api|app|application|client|consumer|customer)?.?(?:id|identifier|key).{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{20})\\b)|(?:(?i)github.?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{40})\\b)|(?:\\b(github_pat_[0-9a-zA-Z_]{82})\\b)|(?:\\b(GR1348941[0-9a-zA-Z_-]{20})(?:\\b|$))|(?:\\b(glpat-[0-9a-zA-Z_-]{20})(?:\\b|$))|(?:\\b(glptt-[0-9a-f]{40})\\b)|(?:(?i)\\b([0-9]+-[a-z0-9_]{32})\\.apps\\.googleusercontent\\.com)|(?:\\b(GOCSPX-[a-zA-Z0-9_-]{28})(?:[^a-zA-Z0-9_-]|$))|(?:(?i)client.?secret.{0,10}\\b([a-z0-9_-]{24})(?:[^a-z0-9_-]|$))|(?:\\b(ya29\\.[0-9A-Za-z_-]{20,1024})(?:[^0-9A-Za-z_-]|$))|(?:\\b(AIza[0-9A-Za-z_-]{35})\\b)|(?:(?i)credentials\\s*\\{(?:\\s*//.*)*\\s*(?:username|password)\\s+['\"]([^'\"]{1,60})['\"](?:\\s*//.*)*\\s*(?:username|password)\\s+['\"]([^'\"]{1,60})['\"])|(?:\\b(eyJrIjoi[A-Za-z0-9]{60,100})\\b)|(?:\\b(glc_eyJrIjoi[A-Za-z0-9]{60,100})\\b)|(?:\\b(glsa_[a-zA-Z0-9]{32}_[a-fA-F0-9]{8})\\b)|(?:(\\$1\\$[./A-Za-z0-9]{8}\\$[./A-Za-z0-9]{22}))|(?:(\\$2[abxy]\\$\\d+\\$[./A-Za-z0-9]{53}))|(?:(?i)heroku.{0,20}key.{0,20}\\b([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\\b)|(?:(?i)jenkins.{0,10}(?:crumb)?.{0,10}\\b([0-9a-f]{32,36})\\b)|(?:\\b(ey[a-zA-Z0-9_-]+\\.ey[a-zA-Z0-9_-]+\\.[a-zA-Z0-9_-]+)(?:[^a-zA-Z0-9_-]|$))|(?:(?i)linkedin.?(?:api|app|application|client|consumer|customer)?.?(?:id|identifier|key).{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{12,14})\\b)|(?:(?i)linkedin.?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{16})\\b)|(?:(?i)(?:mailchimp|mc).{0,20}\\b([a-f0-9]{32}-us[0-9]{1,3})\\b)|(?:(?i)(?:mailgun|mg).{0,20}key-([a-z0-9]{32})\\b)|(?:(?i)(?s)mapbox.{0,30}(pk\\.[a-z0-9\\-+/=]{32,128}\\.[a-z0-9\\-+/=]{20,30})(?:[^a-z0-9\\-+/=]|$))|(?:(?i)(?s)mapbox.{0,30}([st]k\\.[a-z0-9\\-+/=]{32,128}\\.[a-z0-9\\-+/=]{20,30})(?:[^a-z0-9\\-+/=]|$))|(?:(?i)outlook\\.office\\.com/webhook/([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}@[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})/IncomingWebhook/([a-f0-9]{32})/([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}))|(?:(?:(machine\\s+[^\\s]+)|default)\\s+login\\s+([^\\s]+)\\s+password\\s+([^\\s]+))|(?:(?i)\\b([a-z0-9]{6}[a-f0-9]{30}nral)\\b)|(?:(?i)associated with your New Relic account\\.\\s+license_key:\\s*([a-f0-9]{40})\\b)|(?:(?i)\\b(nrak-[a-z0-9]{27})\\b)|(?:(?i)\\b(nraa-[a-f0-9]{27})\\b)|(?:(?i)\\b(nrii-[a-z0-9_-]{32})(?:[^a-z0-9_-]|$))|(?:(?i)\\b(nriq-[a-z0-9_-]{32})(?:[^a-z0-9_-]|$))|(?:(?i)\\b(nrra-[a-f0-9]{42})\\b)|(?:(?i)\\b(px-api-[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})\\b)|(?:(?i)\\b(px-dep-[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})\\b)|(?:\\b(npm_[A-Za-z0-9]{36})\\b)|(?:\\b(oy2[a-z0-9]{43})\\b)|(?:(?i)(?:User|User Id|UserId|Uid)\\s*=\\s*([^\\s;]{3,100})\\s*;[ \\t]*.{0,10}[ \\t]*(?:Password|Pwd)\\s*=\\s*([^\\s;]{3,100})\\s*(?:[;\"']|$))|(?:(?i)(?s)(?:okta|ssws).{0,40}\\b(00[a-z0-9_-]{39})[a-z0-9_]\\b)|(?:\\b(sk-[a-zA-Z0-9]{48})\\b)|(?:-----BEGIN .{0,20} ?PRIVATE KEY ?.{0,20}-----\\s*((?:[a-zA-Z0-9+/=\\s\"',]|\\r|\\n){50,})\\s*-----END .{0,20} ?PRIVATE KEY ?.{0,20}-----)|(?:\\b(PMAK-[a-zA-Z0-9]{24}-[a-zA-Z0-9]{34})\\b)|(?:(?i)psexec.{0,100}-u\\s*(\\S+)\\s+-p\\s*(\\S+))|(?:\\b(pypi-AgEIcHlwaS5vcmc[a-zA-Z0-9_-]{50,})(?:[^a-zA-Z0-9_-]|$))|(?:(?i)\\b(rubygems_[a-f0-9]{48})\\b)|(?:(?i)sauce.{0,50}\\b([a-f0-9-]{36})\\b)|(?:\\b(sgp_[a-zA-Z0-9]{64})\\b)|(?:\\b(SG\\.[0-9A-Za-z_-]{22}\\.[0-9A-Za-z_-]{43})\\b)|(?:\\b((?:[a-zA-Z0-9-]+\\.)*[a-zA-Z0-9-]+\\.myshopify\\.com)\\b)|(?:\\b(shpss_[a-fA-F0-9]{32})\\b)|(?:\\b(shpat_[a-fA-F0-9]{32})\\b)|(?:\\b(shpca_[a-fA-F0-9]{32})\\b)|(?:\\b(shppa_[a-fA-F0-9]{32})\\b)|(?:\\b(xox[baprs]-[a-zA-Z0-9]{10,48})\\b)|(?:\\b(xox[pboa]-[0-9]{12}-[0-9]{12}-[0-9]{12}-[a-z0-9]{32})\\b)|(?:(?i)https://hooks.slack.com/services/(T[a-z0-9_]{8}/B[a-z0-9_]{8,12}/[a-z0-9_]{24}))|(?:(?i)sonar.{0,5}login.{0,5}\\s*\\b([a-f0-9]{40})\\b)|(?:(?i)\\b(sq0atp-[a-z0-9_-]{22})\\b)|(?:(?i)\\b(sq0csp-[a-z0-9_-]{43})\\b)|(?:\\b(hawk\\.[0-9A-Za-z_-]{20}\\.[0-9A-Za-z_-]{20})\\b)|(?:(?i)\\b((?:sk|rk)_live_[a-z0-9]{24})\\b)|(?:(?i)\\b((?:sk|rk)_test_[a-z0-9]{24})\\b)|(?:\\b(\\d+:AA[a-zA-Z0-9_-]{32,33})(?:[^a-zA-Z0-9_-]|$))|(?:(?i)twilio.{0,20}\\b(sk[a-f0-9]{32})\\b)|(?:(?i)\\btwitter.?(?:api|app|application|client|consumer|customer)?.?(?:id|identifier|key).{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{18,25})\\b)|(?:(?i)twitter.?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{35,44})\\b)")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_31(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("(?:(?i)\\b(p8e-[a-z0-9-]{32})(?:[^a-z0-9-]|$))|(?:\\bage1[0-9a-z]{58}\\b)|(?:\\bAGE-SECRET-KEY-1[0-9A-Z]{58}\\b)|(?:(?i)artifactory.{0,50}\\b([a-z0-9]{73})\\b)|(?:\\b((?:A3T[A-Z0-9]|AKIA|AGPA|AIDA|AROA|AIPA|ANPA|ANVA|ASIA)[A-Z0-9]{16})\\b)|(?:(?i)\\baws_?(?:secret)?_?(?:access)?_?(?:key)?[\"'']?\\s{0,30}(?::|=>|=)\\s{0,30}[\"'']?([a-z0-9/+=]{40})\\b)|(?:(?i)aws_?(?:account)_?(?:id)?[\"''`]?\\s{0,30}(?::|=>|=)\\s{0,30}[\"''`]?([0-9]{4}-?[0-9]{4}-?[0-9]{4}))|(?:(?i)(?:aws.?session|aws.?session.?token|aws.?token)[\"''`]?\\s{0,30}(?::|=>|=)\\s{0,30}[\"''`]?([a-z0-9/+=]{16,200})[^a-z0-9/+=])|(?:(?i)amzn\\.mws\\.([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}))|(?:(?i)(?:AccountName|SharedAccessKeyName|SharedSecretIssuer)\\s*=\\s*([^;]{1,80})\\s*;\\s*.{0,10}\\s*(?:AccountKey|SharedAccessKey|SharedSecretValue)\\s*=\\s*([^;]{1,100})(?:;|$))|(?:(https://[a-zA-Z0-9-]+\\.azconfig\\.io);Id=(.{4}-.{2}-.{2}:[a-zA-Z0-9+/]{18,22});Secret=([a-zA-Z0-9+/]{36,50}=))|(?:(?i)codeclima.{0,50}\\b([a-f0-9]{64})\\b)|(?:\\bcio[a-zA-Z0-9]{32}\\b)|(?:(?i)\\b(doo_v1_[a-f0-9]{64})\\b)|(?:(?i)\\b(dop_v1_[a-f0-9]{64})\\b)|(?:(?i)\\b(dor_v1_[a-f0-9]{64})\\b)|(?:\\b(dt0[a-zA-Z]{1}[0-9]{2}\\.[A-Z0-9]{24}\\.[A-Z0-9]{64})\\b)|(?:(?i)\\b(?:facebook|fb).?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{32})\\b)|(?:\\b(EAACEdEose0cBA[a-zA-Z0-9]+)\\b)|(?:(?i)figma.{0,20}\\b([0-9a-f]{4}-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\\b)|(?:(?i)secret.{0,20}\\b([0-9a-z]{32,64})\\b)|(?:(?i)(?:api_key|apikey|access_key|accesskey).{0,3}[ \\t]*(?::|=|:=|=>|,|'|\")[ \\t]*.{0,3}\\b([0-9a-z][0-9a-z\\-._/+]{30,62}[0-9a-z])\\b)|(?:(?:username|USERNAME|user|USER)[ \\t]*=[ \\t]*[\"']([a-zA-Z0-9.@_\\-+]{3,30})[\"']\\s*[,;]?\\s*(?:\\s*(?:\\#|//)[^\\n\\r]*[\\n\\r])*(?:password|pass|PASSWORD|PASS)[ \\t]*=[ \\t]*[\"']([^\"']{5,30})[\"'])|(?:(?:username|USERNAME|user|USER)[ \\t]*=[ \\t]*([a-zA-Z0-9.@_\\-+]{3,30})\\s*;?\\s*(?:\\s*(?:\\#|//)[^\\n\\r]*[\\n\\r])*(?:password|pass|PASSWORD|PASS)[ \\t]*=[ \\t]*(\\S{5,30})(?:\\s|$))|(?:\\b(ghp_[a-zA-Z0-9]{36})\\b)|(?:\\b(gho_[a-zA-Z0-9]{36})\\b)|(?:\\b((?:ghu|ghs)_[a-zA-Z0-9]{36})\\b)|(?:\\b(ghr_[a-zA-Z0-9]{76})\\b)|(?:(?i)(?:github).?(?:api|app|application|client|consumer|customer)?.?(?:id|identifier|key).{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{20})\\b)|(?:(?i)github.?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{40})\\b)|(?:\\b(github_pat_[0-9a-zA-Z_]{82})\\b)|(?:\\b(GR1348941[0-9a-zA-Z_-]{20})(?:\\b|$))|(?:\\b(glpat-[0-9a-zA-Z_-]{20})(?:\\b|$))|(?:\\b(glptt-[0-9a-f]{40})\\b)|(?:(?i)\\b([0-9]+-[a-z0-9_]{32})\\.apps\\.googleusercontent\\.com)|(?:\\b(GOCSPX-[a-zA-Z0-9_-]{28})(?:[^a-zA-Z0-9_-]|$))|(?:(?i)client.?secret.{0,10}\\b([a-z0-9_-]{24})(?:[^a-z0-9_-]|$))|(?:\\b(ya29\\.[0-9A-Za-z_-]{20,1024})(?:[^0-9A-Za-z_-]|$))|(?:\\b(AIza[0-9A-Za-z_-]{35})\\b)|(?:(?i)credentials\\s*\\{(?:\\s*//.*)*\\s*(?:username|password)\\s+['\"]([^'\"]{1,60})['\"](?:\\s*//.*)*\\s*(?:username|password)\\s+['\"]([^'\"]{1,60})['\"])|(?:\\b(eyJrIjoi[A-Za-z0-9]{60,100})\\b)|(?:\\b(glc_eyJrIjoi[A-Za-z0-9]{60,100})\\b)|(?:\\b(glsa_[a-zA-Z0-9]{32}_[a-fA-F0-9]{8})\\b)|(?:(\\$1\\$[./A-Za-z0-9]{8}\\$[./A-Za-z0-9]{22}))|(?:(\\$2[abxy]\\$\\d+\\$[./A-Za-z0-9]{53}))|(?:(?i)heroku.{0,20}key.{0,20}\\b([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\\b)|(?:(?i)jenkins.{0,10}(?:crumb)?.{0,10}\\b([0-9a-f]{32,36})\\b)|(?:\\b(ey[a-zA-Z0-9_-]+\\.ey[a-zA-Z0-9_-]+\\.[a-zA-Z0-9_-]+)(?:[^a-zA-Z0-9_-]|$))|(?:(?i)linkedin.?(?:api|app|application|client|consumer|customer)?.?(?:id|identifier|key).{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{12,14})\\b)|(?:(?i)linkedin.?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{16})\\b)|(?:(?i)(?:mailchimp|mc).{0,20}\\b([a-f0-9]{32}-us[0-9]{1,3})\\b)|(?:(?i)(?:mailgun|mg).{0,20}key-([a-z0-9]{32})\\b)|(?:(?i)(?s)mapbox.{0,30}(pk\\.[a-z0-9\\-+/=]{32,128}\\.[a-z0-9\\-+/=]{20,30})(?:[^a-z0-9\\-+/=]|$))|(?:(?i)(?s)mapbox.{0,30}([st]k\\.[a-z0-9\\-+/=]{32,128}\\.[a-z0-9\\-+/=]{20,30})(?:[^a-z0-9\\-+/=]|$))|(?:(?i)outlook\\.office\\.com/webhook/([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}@[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})/IncomingWebhook/([a-f0-9]{32})/([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}))|(?:(?:(machine\\s+[^\\s]+)|default)\\s+login\\s+([^\\s]+)\\s+password\\s+([^\\s]+))|(?:(?i)\\b([a-z0-9]{6}[a-f0-9]{30}nral)\\b)|(?:(?i)associated with your New Relic account\\.\\s+license_key:\\s*([a-f0-9]{40})\\b)|(?:(?i)\\b(nrak-[a-z0-9]{27})\\b)|(?:(?i)\\b(nraa-[a-f0-9]{27})\\b)|(?:(?i)\\b(nrii-[a-z0-9_-]{32})(?:[^a-z0-9_-]|$))|(?:(?i)\\b(nriq-[a-z0-9_-]{32})(?:[^a-z0-9_-]|$))|(?:(?i)\\b(nrra-[a-f0-9]{42})\\b)|(?:(?i)\\b(px-api-[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})\\b)|(?:(?i)\\b(px-dep-[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})\\b)|(?:\\b(npm_[A-Za-z0-9]{36})\\b)|(?:\\b(oy2[a-z0-9]{43})\\b)|(?:(?i)(?:User|User Id|UserId|Uid)\\s*=\\s*([^\\s;]{3,100})\\s*;[ \\t]*.{0,10}[ \\t]*(?:Password|Pwd)\\s*=\\s*([^\\s;]{3,100})\\s*(?:[;\"']|$))|(?:(?i)(?s)(?:okta|ssws).{0,40}\\b(00[a-z0-9_-]{39})[a-z0-9_]\\b)|(?:\\b(sk-[a-zA-Z0-9]{48})\\b)|(?:-----BEGIN .{0,20} ?PRIVATE KEY ?.{0,20}-----\\s*((?:[a-zA-Z0-9+/=\\s\"',]|\\r|\\n){50,})\\s*-----END .{0,20} ?PRIVATE KEY ?.{0,20}-----)|(?:\\b(PMAK-[a-zA-Z0-9]{24}-[a-zA-Z0-9]{34})\\b)|(?:(?i)psexec.{0,100}-u\\s*(\\S+)\\s+-p\\s*(\\S+))|(?:\\b(pypi-AgEIcHlwaS5vcmc[a-zA-Z0-9_-]{50,})(?:[^a-zA-Z0-9_-]|$))|(?:(?i)\\b(rubygems_[a-f0-9]{48})\\b)|(?:(?i)sauce.{0,50}\\b([a-f0-9-]{36})\\b)|(?:\\b(sgp_[a-zA-Z0-9]{64})\\b)|(?:\\b(SG\\.[0-9A-Za-z_-]{22}\\.[0-9A-Za-z_-]{43})\\b)|(?:\\b((?:[a-zA-Z0-9-]+\\.)*[a-zA-Z0-9-]+\\.myshopify\\.com)\\b)|(?:\\b(shpss_[a-fA-F0-9]{32})\\b)|(?:\\b(shpat_[a-fA-F0-9]{32})\\b)|(?:\\b(shpca_[a-fA-F0-9]{32})\\b)|(?:\\b(shppa_[a-fA-F0-9]{32})\\b)|(?:\\b(xox[baprs]-[a-zA-Z0-9]{10,48})\\b)|(?:\\b(xox[pboa]-[0-9]{12}-[0-9]{12}-[0-9]{12}-[a-z0-9]{32})\\b)|(?:(?i)https://hooks.slack.com/services/(T[a-z0-9_]{8}/B[a-z0-9_]{8,12}/[a-z0-9_]{24}))|(?:(?i)sonar.{0,5}login.{0,5}\\s*\\b([a-f0-9]{40})\\b)|(?:(?i)\\b(sq0atp-[a-z0-9_-]{22})\\b)|(?:(?i)\\b(sq0csp-[a-z0-9_-]{43})\\b)|(?:\\b(hawk\\.[0-9A-Za-z_-]{20}\\.[0-9A-Za-z_-]{20})\\b)|(?:(?i)\\b((?:sk|rk)_live_[a-z0-9]{24})\\b)|(?:(?i)\\b((?:sk|rk)_test_[a-z0-9]{24})\\b)|(?:\\b(\\d+:AA[a-zA-Z0-9_-]{32,33})(?:[^a-zA-Z0-9_-]|$))|(?:(?i)twilio.{0,20}\\b(sk[a-f0-9]{32})\\b)|(?:(?i)\\btwitter.?(?:api|app|application|client|consumer|customer)?.?(?:id|identifier|key).{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{18,25})\\b)|(?:(?i)twitter.?(?:api|app|application|client|consumer|customer|secret|key).?(?:key|oauth|sec|secret)?.{0,2}\\s{0,20}.{0,2}\\s{0,20}.{0,2}\\b([a-z0-9]{35,44})\\b)")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
fn ours_32(h: &str) -> usize {
    run_bytes(Model::Count, &Case32, h.as_bytes())
}
fn theirs_32(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(".*[^A-Z]|[A-Z]")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_32(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build(".*[^A-Z]|[A-Z]")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_32(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(".*[^A-Z]|[A-Z]", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_33(h: &str) -> usize {
    run_bytes(Model::Count, &Case33, h.as_bytes())
}
fn theirs_33(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(".*[^A-Z]|[A-Z]")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_33(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build(".*[^A-Z]|[A-Z]")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_33(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(".*[^A-Z]|[A-Z]", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_34(h: &str) -> usize {
    run_bytes(Model::Count, &Case34, h.as_bytes())
}
fn theirs_34(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(".*[^A-Z]|[A-Z]")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_34(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build(".*[^A-Z]|[A-Z]")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_34(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(".*[^A-Z]|[A-Z]", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_35(h: &str) -> usize {
    run_bytes(Model::Count, &Case35, h.as_bytes())
}
fn theirs_35(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("\\s[A-Z]{2,4}$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_35(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("\\s[A-Z]{2,4}$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_35(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("\\s[A-Z]{2,4}$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_36(h: &str) -> usize {
    run_bytes(Model::Count, &Case36, h.as_bytes())
}
fn theirs_36(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("\\s[A-Z]{2,4}$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_36(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("\\s[A-Z]{2,4}$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_36(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("\\s[A-Z]{2,4}$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_37(h: &str) -> usize {
    run_bytes(Model::Count, &Case37, h.as_bytes())
}
fn theirs_37(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("\\s[A-Z]{2,4}$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_37(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("\\s[A-Z]{2,4}$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_37(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("\\s[A-Z]{2,4}$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_38(h: &str) -> usize {
    run_bytes(Model::Count, &Case38, h.as_bytes())
}
fn theirs_38(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("([0-9A-F]\\x00){16,32}$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_38(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("([0-9A-F]\\x00){16,32}$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_38(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("([0-9A-F]\\x00){16,32}$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_39(h: &str) -> usize {
    run_bytes(Model::Count, &Case39, h.as_bytes())
}
fn theirs_39(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("([0-9A-F]\\x00){16,32}$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_39(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("([0-9A-F]\\x00){16,32}$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_39(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("([0-9A-F]\\x00){16,32}$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_40(h: &str) -> usize {
    run_bytes(Model::Count, &Case40, h.as_bytes())
}
fn theirs_40(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new("([0-9A-F]\\x00){16,32}$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_40(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("([0-9A-F]\\x00){16,32}$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_40(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile("([0-9A-F]\\x00){16,32}$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_41(h: &str) -> usize {
    run_bytes(Model::Count, &Case41, h.as_bytes())
}
fn theirs_41(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(".+\\.(yaml|md)$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_41(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build(".+\\.(yaml|md)$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_41(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(".+\\.(yaml|md)$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_42(h: &str) -> usize {
    run_bytes(Model::Count, &Case42, h.as_bytes())
}
fn theirs_42(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(".+\\.(yaml|md)$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_42(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build(".+\\.(yaml|md)$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_42(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(".+\\.(yaml|md)$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_43(h: &str) -> usize {
    run_bytes(Model::Count, &Case43, h.as_bytes())
}
fn theirs_43(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(".+\\.(yaml|md)$")
            .case_insensitive(false)
            .unicode(false)
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_43(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build(".+\\.(yaml|md)$")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_43(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(".+\\.(yaml|md)$", false, false)
            .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}
fn ours_44(h: &str) -> usize {
    run_bytes(Model::Count, &Case44, h.as_bytes())
}
fn theirs_44(h: &str) -> usize {
    static RE: OnceLock<::regex::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::regex::bytes::RegexBuilder::new(
            "; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\\s{0,5}|\\s{0,5})Build",
        )
        .case_insensitive(false)
        .unicode(false)
        .size_limit(100 * (1 << 20))
        .dfa_size_limit(100 * (1 << 20))
        .build()
        .expect("a benchmark pattern must compile with the reference engine")
    });
    run_reference(Model::Count, re, h.as_bytes())
}
fn pcre2_44(h: &str) -> usize {
    static RE: OnceLock<::pcre2::bytes::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf(false)
            .ucp(false)
            .caseless(false)
            .build("; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\\s{0,5}|\\s{0,5})Build")
            .expect("a supported corpus pattern must compile with PCRE2")
    });
    run_pcre2(Model::Count, re, h.as_bytes())
}
#[cfg(have_re2)]
fn re2_44(h: &str) -> usize {
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        Re2::compile(
            "; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\\s{0,5}|\\s{0,5})Build",
            false,
            false,
        )
        .expect("a supported corpus pattern must compile with RE2")
    });
    run_re2(Model::Count, re, h)
}

pub(crate) static SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "01-literal/sherlock-en",
        group: "Literal search",
        about: "count a literal in English subtitles",
        size: "878.2 KB",
        input: haystack_0,
        ours: ours_0,
        theirs: theirs_0,
    },
    Scenario {
        name: "01-literal/sherlock-casei-en",
        group: "Literal search",
        about: "count a case-insensitive literal in English subtitles",
        size: "878.2 KB",
        input: haystack_0,
        ours: ours_1,
        theirs: theirs_1,
    },
    Scenario {
        name: "01-literal/sherlock-ru",
        group: "Literal search",
        about: "count a Unicode literal in Russian subtitles",
        size: "1.5 MB",
        input: haystack_1,
        ours: ours_2,
        theirs: theirs_2,
    },
    Scenario {
        name: "01-literal/sherlock-casei-ru",
        group: "Literal search",
        about: "count a case-insensitive Unicode literal in Russian subtitles",
        size: "1.5 MB",
        input: haystack_1,
        ours: ours_3,
        theirs: theirs_3,
    },
    Scenario {
        name: "01-literal/sherlock-zh",
        group: "Literal search",
        about: "count a Unicode literal in Chinese subtitles",
        size: "794.4 KB",
        input: haystack_2,
        ours: ours_4,
        theirs: theirs_4,
    },
    Scenario {
        name: "02-literal-alternate/sherlock-en",
        group: "Literal alternation",
        about: "count a 5-way literal alternation in English subtitles",
        size: "878.2 KB",
        input: haystack_0,
        ours: ours_5,
        theirs: theirs_5,
    },
    Scenario {
        name: "02-literal-alternate/sherlock-casei-en",
        group: "Literal alternation",
        about: "count a case-insensitive 5-way literal alternation in English subtitles",
        size: "878.2 KB",
        input: haystack_0,
        ours: ours_6,
        theirs: theirs_6,
    },
    Scenario {
        name: "02-literal-alternate/sherlock-ru",
        group: "Literal alternation",
        about: "count a 5-way Unicode literal alternation in Russian subtitles",
        size: "1.5 MB",
        input: haystack_1,
        ours: ours_7,
        theirs: theirs_7,
    },
    Scenario {
        name: "02-literal-alternate/sherlock-casei-ru",
        group: "Literal alternation",
        about: "count a case-insensitive 5-way Unicode literal alternation in Russian subtitles",
        size: "1.5 MB",
        input: haystack_1,
        ours: ours_8,
        theirs: theirs_8,
    },
    Scenario {
        name: "02-literal-alternate/sherlock-zh",
        group: "Literal alternation",
        about: "count a 5-way Unicode literal alternation in Chinese subtitles",
        size: "794.4 KB",
        input: haystack_2,
        ours: ours_9,
        theirs: theirs_9,
    },
    Scenario {
        name: "03-date/ascii",
        group: "Date extraction",
        about: "span total of an ASCII date-extraction pattern over rustc source",
        size: "262.5 KB",
        input: haystack_3,
        ours: ours_10,
        theirs: theirs_10,
    },
    Scenario {
        name: "03-date/unicode",
        group: "Date extraction",
        about: "span total of a Unicode-aware date-extraction pattern over rustc source",
        size: "262.5 KB",
        input: haystack_3,
        ours: ours_11,
        theirs: theirs_11,
    },
    Scenario {
        name: "04-ruff-noqa/real",
        group: "Ruff noqa directive",
        about: "grep+captures for ruff's own `# noqa` pattern over CPython source",
        size: "31.0 MB",
        input: haystack_4,
        ours: ours_12,
        theirs: theirs_12,
    },
    Scenario {
        name: "04-ruff-noqa/tweaked",
        group: "Ruff noqa directive",
        about: "grep+captures for a simplified `# noqa` pattern over CPython source",
        size: "31.0 MB",
        input: haystack_4,
        ours: ours_13,
        theirs: theirs_13,
    },
    Scenario {
        name: "05-lexer-veryl/single",
        group: "Veryl lexer",
        about: "count+captures for the veryl lexer's token alternation over sample source",
        size: "147.1 KB",
        input: haystack_5,
        ours: ours_14,
        theirs: theirs_14,
    },
    Scenario {
        name: "06-cloud-flare-redos/original",
        group: "Cloudflare ReDoS",
        about: "span total of CloudFlare's 2019-outage pattern over its own trigger string",
        size: "107 B",
        input: haystack_6,
        ours: ours_15,
        theirs: theirs_15,
    },
    Scenario {
        name: "06-cloud-flare-redos/simplified-short",
        group: "Cloudflare ReDoS",
        about: "span total of the simplified pattern over a short trigger string",
        size: "102 B",
        input: haystack_7,
        ours: ours_16,
        theirs: theirs_16,
    },
    Scenario {
        name: "06-cloud-flare-redos/simplified-long",
        group: "Cloudflare ReDoS",
        about: "span total of the simplified pattern over a longer trigger file",
        size: "9.8 KB",
        input: haystack_8,
        ours: ours_17,
        theirs: theirs_17,
    },
    Scenario {
        name: "07-unicode-character-data/parse-line",
        group: "Unicode Character Database",
        about: "grep+captures for ucd-parse's line pattern over UnicodeData.txt",
        size: "1.8 MB",
        input: haystack_9,
        ours: ours_18,
        theirs: theirs_18,
    },
    Scenario {
        name: "08-words/all-english",
        group: "Word boundaries",
        about: "span total of all words in 2,500 lines of English subtitles",
        size: "74.6 KB",
        input: haystack_10,
        ours: ours_19,
        theirs: theirs_19,
    },
    Scenario {
        name: "08-words/all-russian",
        group: "Word boundaries",
        about: "span total of all Unicode words in 2,500 lines of Russian subtitles",
        size: "121.0 KB",
        input: haystack_11,
        ours: ours_20,
        theirs: theirs_20,
    },
    Scenario {
        name: "08-words/long-english",
        group: "Word boundaries",
        about: "span total of 12+ letter words in 2,500 lines of English subtitles",
        size: "74.6 KB",
        input: haystack_10,
        ours: ours_21,
        theirs: theirs_21,
    },
    Scenario {
        name: "08-words/long-russian",
        group: "Word boundaries",
        about: "span total of 12+ letter Unicode words in 2,500 lines of Russian subtitles",
        size: "121.0 KB",
        input: haystack_11,
        ours: ours_22,
        theirs: theirs_22,
    },
    Scenario {
        name: "09-aws-keys/full",
        group: "AWS key scanning",
        about: "grep+captures for a full AWS-key/secret-pair pattern over CPython source",
        size: "31.0 MB",
        input: haystack_4,
        ours: ours_23,
        theirs: theirs_23,
    },
    Scenario {
        name: "09-aws-keys/quick",
        group: "AWS key scanning",
        about: "grep for a quick AWS-access-key-only pattern over CPython source",
        size: "31.0 MB",
        input: haystack_4,
        ours: ours_24,
        theirs: theirs_24,
    },
    Scenario {
        name: "10-bounded-repeat/letters-en",
        group: "Bounded repeats",
        about: "count 8-13 letter runs in 5,000 lines of English subtitles",
        size: "148.0 KB",
        input: haystack_12,
        ours: ours_25,
        theirs: theirs_25,
    },
    Scenario {
        name: "10-bounded-repeat/letters-ru",
        group: "Bounded repeats",
        about: "count 8-13 Unicode-letter runs in 5,000 lines of Russian subtitles",
        size: "243.1 KB",
        input: haystack_13,
        ours: ours_26,
        theirs: theirs_26,
    },
    Scenario {
        name: "10-bounded-repeat/context",
        group: "Bounded repeats",
        about: "count a bounded-repeat context pattern over the full rustc source file",
        size: "7.0 MB",
        input: haystack_14,
        ours: ours_27,
        theirs: theirs_27,
    },
    Scenario {
        name: "10-bounded-repeat/capitals",
        group: "Bounded repeats",
        about: "count runs of capitalized words over the full rustc source file",
        size: "7.0 MB",
        input: haystack_14,
        ours: ours_28,
        theirs: theirs_28,
    },
    Scenario {
        name: "11-unstructured-to-json/extract",
        group: "Unstructured log to JSON",
        about: "grep+captures for a log-token pattern over a sample log file",
        size: "23.4 KB",
        input: haystack_15,
        ours: ours_29,
        theirs: theirs_29,
    },
    Scenario {
        name: "12-dictionary/single",
        group: "Dictionary alternation",
        about: "count matches of a single, large single-pattern dictionary alternation",
        size: "60.0 KB",
        input: haystack_16,
        ours: ours_30,
        theirs: theirs_30,
    },
    Scenario {
        name: "13-noseyparker/single",
        group: "Secret scanning",
        about: "count matches of noseyparker's rules combined into a single pattern",
        size: "31.0 MB",
        input: haystack_4,
        ours: ours_31,
        theirs: theirs_31,
    },
    Scenario {
        name: "14-quadratic/1x",
        group: "Quadratic backtracking",
        about: "count an adversarial alternation over 100 repeats of a worst-case input",
        size: "100 B",
        input: haystack_17,
        ours: ours_32,
        theirs: theirs_32,
    },
    Scenario {
        name: "14-quadratic/2x",
        group: "Quadratic backtracking",
        about: "count the same pattern over 200 repeats",
        size: "200 B",
        input: haystack_18,
        ours: ours_33,
        theirs: theirs_33,
    },
    Scenario {
        name: "14-quadratic/10x",
        group: "Quadratic backtracking",
        about: "count the same pattern over 1,000 repeats",
        size: "1000 B",
        input: haystack_19,
        ours: ours_34,
        theirs: theirs_34,
    },
    Scenario {
        name: "15-end-anchored/class-suffix-256",
        group: "End-anchored misses",
        about: "reject a 256-byte miss before a short bounded class suffix",
        size: "256 B",
        input: haystack_20,
        ours: ours_35,
        theirs: theirs_35,
    },
    Scenario {
        name: "15-end-anchored/class-suffix-4k",
        group: "End-anchored misses",
        about: "reject a 4 KiB miss before a short bounded class suffix",
        size: "4.0 KB",
        input: haystack_21,
        ours: ours_36,
        theirs: theirs_36,
    },
    Scenario {
        name: "15-end-anchored/class-suffix-64k",
        group: "End-anchored misses",
        about: "reject a 64 KiB miss before a short bounded class suffix",
        size: "64.0 KB",
        input: haystack_22,
        ours: ours_37,
        theirs: theirs_37,
    },
    Scenario {
        name: "15-end-anchored/nul-pairs-256",
        group: "End-anchored misses",
        about: "reject a 256-byte miss before a bounded repeated NUL pair",
        size: "256 B",
        input: haystack_20,
        ours: ours_38,
        theirs: theirs_38,
    },
    Scenario {
        name: "15-end-anchored/nul-pairs-4k",
        group: "End-anchored misses",
        about: "reject a 4 KiB miss before a bounded repeated NUL pair",
        size: "4.0 KB",
        input: haystack_21,
        ours: ours_39,
        theirs: theirs_39,
    },
    Scenario {
        name: "15-end-anchored/nul-pairs-64k",
        group: "End-anchored misses",
        about: "reject a 64 KiB miss before a bounded repeated NUL pair",
        size: "64.0 KB",
        input: haystack_22,
        ours: ours_40,
        theirs: theirs_40,
    },
    Scenario {
        name: "15-end-anchored/extension-filter-256",
        group: "End-anchored misses",
        about: "reject a 256-byte broad-prefix extension-filter miss",
        size: "256 B",
        input: haystack_20,
        ours: ours_41,
        theirs: theirs_41,
    },
    Scenario {
        name: "15-end-anchored/extension-filter-4k",
        group: "End-anchored misses",
        about: "reject a 4 KiB broad-prefix extension-filter miss",
        size: "4.0 KB",
        input: haystack_21,
        ours: ours_42,
        theirs: theirs_42,
    },
    Scenario {
        name: "15-end-anchored/extension-filter-64k",
        group: "End-anchored misses",
        about: "reject a 64 KiB broad-prefix extension-filter miss",
        size: "64.0 KB",
        input: haystack_22,
        ours: ours_43,
        theirs: theirs_43,
    },
    Scenario {
        name: "15-candidate-dense/ideos-build",
        group: "Candidate-dense misses",
        about: "reject dense inner-literal candidates in a bounded captured record",
        size: "8.0 KB",
        input: haystack_23,
        ours: ours_44,
        theirs: theirs_44,
    },
];

/// The PCRE2/RE2 comparison arm for every case above, in the same order, matched by name.
pub(crate) static COMPARISON_SCENARIOS: &[ComparisonScenario] = &[
    ComparisonScenario {
        name: "01-literal/sherlock-en",
        pcre2: EngineArm::Supported(pcre2_0),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_0)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "01-literal/sherlock-casei-en",
        pcre2: EngineArm::Supported(pcre2_1),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_1)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "01-literal/sherlock-ru",
        pcre2: EngineArm::Supported(pcre2_2),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_2)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "01-literal/sherlock-casei-ru",
        pcre2: EngineArm::Supported(pcre2_3),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_3)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "01-literal/sherlock-zh",
        pcre2: EngineArm::Supported(pcre2_4),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_4)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "02-literal-alternate/sherlock-en",
        pcre2: EngineArm::Supported(pcre2_5),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_5)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "02-literal-alternate/sherlock-casei-en",
        pcre2: EngineArm::Supported(pcre2_6),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_6)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "02-literal-alternate/sherlock-ru",
        pcre2: EngineArm::Supported(pcre2_7),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_7)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "02-literal-alternate/sherlock-casei-ru",
        pcre2: EngineArm::Supported(pcre2_8),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_8)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "02-literal-alternate/sherlock-zh",
        pcre2: EngineArm::Supported(pcre2_9),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_9)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "03-date/ascii",
        pcre2: EngineArm::Supported(pcre2_10),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_10)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "03-date/unicode",
        pcre2: EngineArm::Supported(pcre2_11),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Unsupported(
                    "RE2 always treats \\d and \\s as ASCII-only Perl classes, never Unicode-aware, regardless of the UTF-8/Latin-1 encoding option; this case's Unicode-aware variant needs Unicode-aware \\d/\\s semantics that RE2 cannot provide, so it returns the ASCII-mode count instead of the expected one.",
                )
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "04-ruff-noqa/real",
        pcre2: EngineArm::Supported(pcre2_12),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_12)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "04-ruff-noqa/tweaked",
        pcre2: EngineArm::Supported(pcre2_13),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_13)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "05-lexer-veryl/single",
        pcre2: EngineArm::Supported(pcre2_14),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_14)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "06-cloud-flare-redos/original",
        pcre2: EngineArm::Supported(pcre2_15),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_15)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "06-cloud-flare-redos/simplified-short",
        pcre2: EngineArm::Supported(pcre2_16),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_16)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "06-cloud-flare-redos/simplified-long",
        pcre2: EngineArm::Supported(pcre2_17),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_17)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "07-unicode-character-data/parse-line",
        pcre2: EngineArm::Supported(pcre2_18),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_18)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "08-words/all-english",
        pcre2: EngineArm::Supported(pcre2_19),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_19)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "08-words/all-russian",
        pcre2: EngineArm::Supported(pcre2_20),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Unsupported(
                    "RE2 always treats \\w (and \\b's word-character test) as ASCII-only, never Unicode-aware, so it cannot recognise Cyrillic word characters; see https://github.com/google/re2/wiki/Syntax.",
                )
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "08-words/long-english",
        pcre2: EngineArm::Supported(pcre2_21),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_21)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "08-words/long-russian",
        pcre2: EngineArm::Supported(pcre2_22),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Unsupported(
                    "RE2 always treats \\w (and \\b's word-character test) as ASCII-only, never Unicode-aware, so it cannot recognise Cyrillic word characters; see https://github.com/google/re2/wiki/Syntax.",
                )
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "09-aws-keys/full",
        pcre2: EngineArm::Supported(pcre2_23),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_23)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "09-aws-keys/quick",
        pcre2: EngineArm::Supported(pcre2_24),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_24)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "10-bounded-repeat/letters-en",
        pcre2: EngineArm::Supported(pcre2_25),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_25)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "10-bounded-repeat/letters-ru",
        pcre2: EngineArm::Supported(pcre2_26),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_26)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "10-bounded-repeat/context",
        pcre2: EngineArm::Supported(pcre2_27),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_27)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "10-bounded-repeat/capitals",
        pcre2: EngineArm::Supported(pcre2_28),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_28)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "11-unstructured-to-json/extract",
        pcre2: EngineArm::Supported(pcre2_29),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_29)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "12-dictionary/single",
        pcre2: EngineArm::Unsupported(
            "PCRE2's default 8-bit build uses a 2-byte internal offset width (LINK_SIZE=2), capping compiled pattern size; this ~44 KB, 2,663-branch literal alternation exceeds it, so PCRE2 refuses to compile with \"regular expression is too large\" (both the system library and pcre2-sys's vendored static build share this default).",
        ),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_30)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "13-noseyparker/single",
        pcre2: EngineArm::Supported(pcre2_31),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Unsupported(
                    "RE2's parser hardcodes a maximum counted-repetition bound of 1000 (not configurable via RE2::Options); this pattern's combined rule set includes a {20,1024} bound, exceeding it, so RE2 refuses to compile with \"invalid repetition size\".",
                )
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "14-quadratic/1x",
        pcre2: EngineArm::Supported(pcre2_32),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_32)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "14-quadratic/2x",
        pcre2: EngineArm::Supported(pcre2_33),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_33)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "14-quadratic/10x",
        pcre2: EngineArm::Supported(pcre2_34),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_34)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-end-anchored/class-suffix-256",
        pcre2: EngineArm::Supported(pcre2_35),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_35)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-end-anchored/class-suffix-4k",
        pcre2: EngineArm::Supported(pcre2_36),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_36)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-end-anchored/class-suffix-64k",
        pcre2: EngineArm::Supported(pcre2_37),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_37)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-end-anchored/nul-pairs-256",
        pcre2: EngineArm::Supported(pcre2_38),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_38)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-end-anchored/nul-pairs-4k",
        pcre2: EngineArm::Supported(pcre2_39),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_39)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-end-anchored/nul-pairs-64k",
        pcre2: EngineArm::Supported(pcre2_40),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_40)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-end-anchored/extension-filter-256",
        pcre2: EngineArm::Supported(pcre2_41),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_41)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-end-anchored/extension-filter-4k",
        pcre2: EngineArm::Supported(pcre2_42),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_42)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-end-anchored/extension-filter-64k",
        pcre2: EngineArm::Supported(pcre2_43),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_43)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
    ComparisonScenario {
        name: "15-candidate-dense/ideos-build",
        pcre2: EngineArm::Supported(pcre2_44),
        re2: {
            #[cfg(have_re2)]
            {
                EngineArm::Supported(re2_44)
            }
            #[cfg(not(have_re2))]
            {
                EngineArm::Unsupported(super::support::RE2_UNAVAILABLE)
            }
        },
    },
];

/// `(scenario name, expected count)` for every case above, checked by the corpus parity tests.
pub(crate) static EXPECTED_COUNTS: &[(&str, usize)] = &[
    ("01-literal/sherlock-en", 513),
    ("01-literal/sherlock-casei-en", 522),
    ("01-literal/sherlock-ru", 724),
    ("01-literal/sherlock-casei-ru", 746),
    ("01-literal/sherlock-zh", 30),
    ("02-literal-alternate/sherlock-en", 714),
    ("02-literal-alternate/sherlock-casei-en", 725),
    ("02-literal-alternate/sherlock-ru", 899),
    ("02-literal-alternate/sherlock-casei-ru", 971),
    ("02-literal-alternate/sherlock-zh", 207),
    ("03-date/ascii", 111_817),
    ("03-date/unicode", 111_841),
    ("04-ruff-noqa/real", 84),
    ("04-ruff-noqa/tweaked", 44),
    ("05-lexer-veryl/single", 124_800),
    ("06-cloud-flare-redos/original", 107),
    ("06-cloud-flare-redos/simplified-short", 102),
    ("06-cloud-flare-redos/simplified-long", 10000),
    ("07-unicode-character-data/parse-line", 558_784),
    ("08-words/all-english", 56691),
    ("08-words/all-russian", 107_391),
    ("08-words/long-english", 839),
    ("08-words/long-russian", 5481),
    ("09-aws-keys/full", 0),
    ("09-aws-keys/quick", 0),
    ("10-bounded-repeat/letters-en", 1833),
    ("10-bounded-repeat/letters-ru", 3475),
    ("10-bounded-repeat/context", 53),
    ("10-bounded-repeat/capitals", 11),
    ("11-unstructured-to-json/extract", 600),
    ("12-dictionary/single", 1),
    ("13-noseyparker/single", 55),
    ("14-quadratic/1x", 100),
    ("14-quadratic/2x", 200),
    ("14-quadratic/10x", 1000),
    ("15-end-anchored/class-suffix-256", 0),
    ("15-end-anchored/class-suffix-4k", 0),
    ("15-end-anchored/class-suffix-64k", 0),
    ("15-end-anchored/nul-pairs-256", 0),
    ("15-end-anchored/nul-pairs-4k", 0),
    ("15-end-anchored/nul-pairs-64k", 0),
    ("15-end-anchored/extension-filter-256", 0),
    ("15-end-anchored/extension-filter-4k", 0),
    ("15-end-anchored/extension-filter-64k", 0),
    ("15-candidate-dense/ideos-build", 0),
];
