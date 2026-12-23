use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{
    Client, Course, Jxb, def,
    error::{Error, R},
    utils::{
        ToJson,
        macros::{debug, info, trace, warn},
    },
};

fn search_filters(q: &str) -> HashMap<String, &str> {
    q.split_whitespace()
        .enumerate()
        .map(|(index, term)| (format!("filter_list[{index}]"), term))
        .collect()
}

impl Client {
    /// 查询教学班参数，需要精确的搜索
    pub async fn fetch_courses(&self, q: &str) -> R<Course> {
        info!("查询课程，q: {}", q);

        let xkkz_id = self
            .stores
            .get("xkkz_id")
            .filter(|id| !id.is_empty())
            .ok_or_else(|| Error::Missing("xkkz_id".into()))?;

        #[derive(Serialize, Debug)]
        struct PartDisplayRequestData<'a> {
            #[serde(flatten)]
            filter_list: HashMap<String, &'a str>,
            rwlx: &'a str,
            xklc: &'a str,
            xkly: &'a str,
            bklx_id: &'a str,
            sfkkjyxdxnxq: &'a str,
            kzkcgs: &'a str,
            xqh_id: &'a str,
            jg_id: &'a str,
            njdm_id_1: &'a str,
            zyh_id_1: &'a str,
            gnjkxdnj: &'a str,
            zyh_id: &'a str,
            zyfx_id: &'a str,
            njdm_id: &'a str,
            bh_id: &'a str,
            bjgkczxbbjwcx: &'a str,
            xbm: &'a str,
            xslbdm: &'a str,
            mzm: &'a str,
            xz: &'a str,
            ccdm: &'a str,
            xsbj: &'a str,
            sfkknj: &'a str,
            sfkkzy: &'a str,
            kzybkxy: &'a str,
            sfznkx: &'a str,
            zdkxms: &'a str,
            sfkxq: &'a str,
            bhbcyxkjxb: &'a str,
            sfkcfx: &'a str,
            kkbk: &'a str,
            kkbkdj: &'a str,
            bklbkcj: &'a str,
            sfkgbcx: &'a str,
            sfrxtgkcxd: &'a str,
            tykczgxdcs: &'a str,
            xkxnm: &'a str,
            xkxqm: &'a str,
            kklxdm: &'a str,
            bbhzxjxb: &'a str,
            zxgbxkkg: &'a str,
            xkkz_id: &'a str,
            rlkz: &'a str,
            xkzgbj: &'a str,
            kspage: &'a str,
            jspage: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            jxbzb: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            zh: Option<&'a str>,
        }

        let part_display_data = PartDisplayRequestData {
            filter_list: search_filters(q),
            rwlx: self.use_store("rwlx"),
            xklc: self.use_store("xklc"),
            xkly: self.use_store("xkly"),
            bklx_id: self.use_store("bklx_id"),
            sfkkjyxdxnxq: self.use_store("sfkkjyxdxnxq"),
            kzkcgs: self.use_store("kzkcgs"),
            xqh_id: self.use_store("xqh_id"),
            jg_id: self.use_store("jg_id_1"),
            njdm_id_1: self.use_store("njdm_id_1"),
            zyh_id_1: self.use_store("zyh_id_1"),
            gnjkxdnj: self.use_store("gnjkxdnj"),
            zyh_id: self.use_store("zyh_id"),
            zyfx_id: self.use_store("zyfx_id"),
            njdm_id: self.use_store("njdm_id"),
            bh_id: self.use_store("bh_id"),
            bjgkczxbbjwcx: self.use_store("bjgkczxbbjwcx"),
            xbm: self.use_store("xbm"),
            xslbdm: self.use_store("xslbdm"),
            mzm: self.use_store("mzm"),
            xz: self.use_store("xz"),
            ccdm: self.use_store("ccdm"),
            xsbj: self.use_store("xsbj"),
            sfkknj: self.use_store("sfkknj"),
            sfkkzy: self.use_store("sfkkzy"),
            kzybkxy: self.use_store("kzybkxy"),
            sfznkx: self.use_store("sfznkx"),
            zdkxms: self.use_store("zdkxms"),
            sfkxq: self.use_store("sfkxq"),
            bhbcyxkjxb: self.use_store("bhbcyxkjxb"),
            sfkcfx: self.use_store("sfkcfx"),
            kkbk: self.use_store("kkbk"),
            kkbkdj: self.use_store("kkbkdj"),
            bklbkcj: self.use_store("bklbkcj"),
            sfkgbcx: self.use_store("sfkgbcx"),
            sfrxtgkcxd: self.use_store("sfrxtgkcxd"),
            tykczgxdcs: self.use_store("tykczgxdcs"),
            xkxnm: self.use_store("xkxnm"),
            xkxqm: self.use_store("xkxqm"),
            kklxdm: self.use_store("kklxdm"),
            bbhzxjxb: self.use_store("bbhzxjxb"),
            zxgbxkkg: self.use_store("zxgbxkkg"),
            xkkz_id,
            rlkz: self.use_store("rlkz"),
            xkzgbj: self.use_store("xkzgbj"),
            kspage: "1",
            // 新搜索从第一页开始，页面未配置每页条数时默认 10 条。
            jspage: self.use_store("xkmcjzxskcs").parse().unwrap_or(10),
            jxbzb: (self.use_store("jxbzbkg") == "1").then(|| self.use_store("jxbzb").as_str()),
            zh: (self.use_store("jxbzhkg") == "1").then(|| self.use_store("zh").as_str()),
        };

        #[derive(Deserialize, Debug)]
        struct PartDisplayResponseData {
            #[serde(rename = "tmpList")]
            tmp_list: Vec<PartDisplayResponseInnerData>,
        }

        #[derive(Deserialize, Debug)]
        struct PartDisplayResponseInnerData {
            kch_id: String,
            kch: String,
            kcmc: String,
            xf: String,
            cxbj: String,
            xxkbj: String,
            fxbj: String,
        }

        trace!("part_display request");

        let part_display_res = self
            .post(def::SELECT_COURSE_PART_DISPLAY_URL)?
            .form(&part_display_data)
            .send()
            .await?
            .jsonr::<PartDisplayResponseData>()
            .await?;

        debug!("part_display {:#?}", part_display_res);

        let first_course = part_display_res
            .tmp_list
            .into_iter()
            .next()
            .ok_or(Error::JxbNotFound("~.tmpList.0"))?;

        #[derive(Serialize, Debug)]
        struct QueryDoWithCouresIdRequestData<'a> {
            #[serde(flatten)]
            filter_list: HashMap<String, &'a str>,
            rwlx: &'a str,
            xkly: &'a str,
            bklx_id: &'a str,
            sfkkjyxdxnxq: &'a str,
            kzkcgs: &'a str,
            xqh_id: &'a str,
            jg_id: &'a str,
            zyh_id: &'a str,
            zyfx_id: &'a str,
            txbsfrl: &'a str,
            njdm_id: &'a str,
            bh_id: &'a str,
            xbm: &'a str,
            xslbdm: &'a str,
            mzm: &'a str,
            xz: &'a str,
            ccdm: &'a str,
            xsbj: &'a str,
            sfkknj: &'a str,
            gnjkxdnj: &'a str,
            sfkkzy: &'a str,
            kzybkxy: &'a str,
            sfznkx: &'a str,
            zdkxms: &'a str,
            sfkxq: &'a str,
            bhbcyxkjxb: &'a str,
            sfkcfx: &'a str,
            bbhzxjxb: &'a str,
            kkbk: &'a str,
            kkbkdj: &'a str,
            bklbkcj: &'a str,
            xkxnm: &'a str,
            xkxqm: &'a str,
            xkxskcgskg: &'a str,
            rlkz: &'a str,
            cdrlkz: &'a str,
            cxcykclxxskg: &'a str,
            rlzlkz: &'a str,
            kklxdm: &'a str,
            kch_id: &'a str,
            jxbzcxskg: &'a str,
            zxgbxkkg: &'a str,
            xklc: &'a str,
            xkkz_id: &'a str,
            cxbj: &'a str,
            fxbj: &'a str,
        }

        let query_do_data = QueryDoWithCouresIdRequestData {
            filter_list: search_filters(q),
            rwlx: self.use_store("rwlx"),
            xkly: self.use_store("xkly"),
            bklx_id: self.use_store("bklx_id"),
            sfkkjyxdxnxq: self.use_store("sfkkjyxdxnxq"),
            kzkcgs: self.use_store("kzkcgs"),
            xqh_id: self.use_store("xqh_id"),
            jg_id: self.use_store("jg_id_1"),
            zyh_id: self.use_store("zyh_id"),
            zyfx_id: self.use_store("zyfx_id"),
            txbsfrl: self.use_store("txbsfrl"),
            njdm_id: self.use_store("njdm_id"),
            bh_id: self.use_store("bh_id"),
            xbm: self.use_store("xbm"),
            xslbdm: self.use_store("xslbdm"),
            mzm: self.use_store("mzm"),
            xz: self.use_store("xz"),
            ccdm: self.use_store("ccdm"),
            xsbj: self.use_store("xsbj"),
            sfkknj: self.use_store("sfkknj"),
            gnjkxdnj: self.use_store("gnjkxdnj"),
            sfkkzy: self.use_store("sfkkzy"),
            kzybkxy: self.use_store("kzybkxy"),
            sfznkx: self.use_store("sfznkx"),
            zdkxms: self.use_store("zdkxms"),
            sfkxq: self.use_store("sfkxq"),
            bhbcyxkjxb: self.use_store("bhbcyxkjxb"),
            sfkcfx: self.use_store("sfkcfx"),
            bbhzxjxb: self.use_store("bbhzxjxb"),
            kkbk: self.use_store("kkbk"),
            kkbkdj: self.use_store("kkbkdj"),
            bklbkcj: self.use_store("bklbkcj"),
            xkxnm: self.use_store("xkxnm"),
            xkxqm: self.use_store("xkxqm"),
            xkxskcgskg: self.use_store("xkxskcgskg"),
            rlkz: self.use_store("rlkz"),
            cdrlkz: self.use_store("cdrlkz"),
            cxcykclxxskg: self.use_store("cxcykclxxskg"),
            rlzlkz: self.use_store("rlzlkz"),
            kklxdm: self.use_store("kklxdm"),
            kch_id: &first_course.kch_id,
            jxbzcxskg: self.use_store("jxbzcxskg"),
            zxgbxkkg: self.use_store("zxgbxkkg"),
            xklc: self.use_store("xklc"),
            xkkz_id,
            cxbj: &first_course.cxbj,
            fxbj: &first_course.fxbj,
        };

        // #[allow(unused)]
        #[derive(Deserialize, Debug)]
        struct SelectCourseQueryDoWithCourseIdResponseInnerData {
            //返回值是一个列表
            do_jxb_id: String, //执行id
            jsxx: String,      //教师信息
            jxb_id: String,    //教学班id
            // jxdd: String,      //教学地点
            sksj: String, //上课时间  星期四第9-10节{9-16周}
                          // xqumc: String,     //校区名称
        }

        trace!("query_do request");

        let query_do_res = self
            .post(def::SELECT_COURSE_QUERY_DO_WITH_COURSE_ID_URL)?
            .form(&query_do_data)
            .send()
            .await?
            .jsonr::<Vec<SelectCourseQueryDoWithCourseIdResponseInnerData>>()
            .await?;

        debug!("query_do {:#?}", query_do_res);

        let return_data = Course {
            xkkz_id: xkkz_id.clone(),
            kch_id: first_course.kch_id,
            kcmc: format!(
                "({}){} - {} 学分",
                first_course.kch, first_course.kcmc, first_course.xf
            ),
            cxbj: first_course.cxbj,
            xxkbj: first_course.xxkbj,
            jxb: query_do_res
                .into_iter()
                .map(|item| Jxb {
                    jxb_id: item.jxb_id,
                    do_id: item.do_jxb_id,
                    jsxx: item.jsxx,
                    sksj: item.sksj,
                })
                .collect(),
        };

        if return_data.jxb.is_empty() {
            warn!("{} 查询教学班为空", q);
        }

        info!("获取课程信息成功");

        debug!("课程信息 {:#?}", return_data);

        Ok(return_data)
    }
}

#[cfg(test)]
mod tests {
    use super::search_filters;

    #[test]
    fn search_filters_split_terms_and_ignore_extra_whitespace() {
        let filters = search_filters("  data structures\talgorithms  ");

        assert_eq!(filters.len(), 3);
        assert_eq!(filters.get("filter_list[0]"), Some(&"data"));
        assert_eq!(filters.get("filter_list[1]"), Some(&"structures"));
        assert_eq!(filters.get("filter_list[2]"), Some(&"algorithms"));
    }
}
