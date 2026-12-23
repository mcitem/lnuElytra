use serde::{Deserialize, Serialize};

use crate::{
    Client, Course, def,
    error::R,
    utils::{
        ToJson,
        macros::{debug, info, trace, warn},
    },
};

impl Client {
    /// 使用旧版选课接口提交选课请求
    pub async fn select_course(
        &self,
        course_id: &str,
        course_do_id: &str,
    ) -> R<SelectCourseResponse> {
        info!("执行选课");

        #[derive(Serialize, Debug)]
        struct SelectCourseData<'a> {
            jxb_ids: &'a str,
            kch_id: &'a str,
            qz: &'a str,
            njdm_id: &'a str,
            zyh_id: &'a str,
        }

        let res = self
            .post(def::SELECT_COURSE_URL)?
            .form(&SelectCourseData {
                jxb_ids: course_do_id,
                kch_id: course_id,
                qz: "0",
                njdm_id: self.use_store("njdm_id"),
                zyh_id: self.use_store("zyh_id"),
            })
            .send()
            .await?;

        let res = res.jsonr::<SelectCourseResponse>().await?;

        if res.is_success() {
            info!("选课成功");
        } else {
            warn!("选课失败: {}", res.msg().unwrap_or("未知错误"));
        }

        debug!("选课结果: {:?}", res);

        Ok(res)
    }

    /// 提交普通单教学班选课。权重和教材选择依赖页面交互，此处不额外请求。
    pub async fn select_course_jk(
        &self,
        course: &Course,
        course_do_id: &str,
    ) -> R<SelectCourseResponse> {
        info!("执行选课");

        #[derive(Serialize, Debug)]
        struct SelectCourseData<'a> {
            jxb_ids: &'a str,
            kch_id: &'a str,
            kcmc: &'a str,
            rwlx: &'a str,
            rlkz: &'a str,
            cdrlkz: &'a str,
            rlzlkz: &'a str,
            sxbj: &'a str,
            xxkbj: &'a str,
            qz: &'a str,
            cxbj: &'a str,
            xkkz_id: &'a str,
            njdm_id: &'a str,
            zyh_id: &'a str,
            kklxdm: &'a str,
            xklc: &'a str,
            xkxnm: &'a str,
            xkxqm: &'a str,
            jcxx_id: &'a str,
        }

        trace!("发送请求选课");

        let rlkz = self.use_store("rlkz");
        let cdrlkz = self.use_store("cdrlkz");
        let rlzlkz = self.use_store("rlzlkz");
        let sxbj = if rlkz == "1" || cdrlkz == "1" || rlzlkz == "1" {
            "1"
        } else {
            "0"
        };

        let res = self
            .post(def::SELECT_COURSE_URL_JK)?
            .form(&SelectCourseData {
                jxb_ids: course_do_id,
                kch_id: &course.kch_id,
                kcmc: &course.kcmc,
                rwlx: self.use_store("rwlx"),
                rlkz,
                cdrlkz,
                rlzlkz,
                sxbj,
                xxkbj: &course.xxkbj,
                qz: "0",
                cxbj: &course.cxbj,
                xkkz_id: &course.xkkz_id,
                njdm_id: self.use_store("njdm_id"),
                zyh_id: self.use_store("zyh_id"),
                kklxdm: self.use_store("kklxdm"),
                xklc: self.use_store("xklc"),
                xkxnm: self.use_store("xkxnm"),
                xkxqm: self.use_store("xkxqm"),
                jcxx_id: "",
            })
            .send()
            .await?;

        let res = res.jsonr::<SelectCourseResponse>().await?;

        if res.is_success() {
            info!("选课成功");
        } else {
            warn!("选课失败: {}", res.msg().unwrap_or("未知错误"));
        }

        debug!("选课结果: {:?}", res);

        Ok(res)
    }
}

/// { flag: "1", msg: None }
///
/// { flag: "0", msg: Some("对不起，当前未开放选课！") }
///
/// { flag: "0", msg: Some("选课频率过高，请稍后重试！") }
///
/// { flag: "0", msg: Some("一门课程只能选一个教学班，不可再选！") }
///
/// { flag: "0", msg: Some("超过体育分项本学期本专业最高选课门次限制，不可选！") }
///
/// { flag: "0", msg: Some("超过通识选修课本学期本专业最高选课门次限制，不可选！") }
#[cfg_attr(
    feature = "__pyo3",
    cfg_attr(test, pyo3_stub_gen::derive::gen_stub_pyclass),
    pyo3::pyclass(get_all)
)]
#[derive(Deserialize, Debug)]
pub struct SelectCourseResponse {
    pub flag: String,
    pub msg: Option<String>,
}

impl SelectCourseResponse {
    pub fn is_success(&self) -> bool {
        matches!(self.flag.as_str(), "1" | "3" | "6")
    }

    pub fn msg(&self) -> Option<&str> {
        self.msg.as_deref()
    }
}
