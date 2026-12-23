use serde::Serialize;

use crate::{
    Client, def,
    error::{Error, R},
    utils::{ToHtml, macros::info},
};

impl Client {
    // 与 zzxkYzb.js 首页加载时的赋值一致，后续查询和提交共用当前页签的值。
    fn init_first_tab(&mut self) -> R {
        for (key, first) in [
            ("kklxdm", "firstKklxdm"),
            ("kklxmc", "firstKklxmc"),
            ("xkkz_id", "firstXkkzId"),
            ("njdm_id", "firstNjdmId"),
            ("zyh_id", "firstZyhId"),
        ] {
            if let Some(value) = self.stores.get(first).cloned() {
                self.stores.insert(key.into(), value);
            }
        }
        if self.use_store("firstXkkzId").is_empty() {
            return Err(Error::NotyetStarted);
        }
        if self.use_store("kklxdm").is_empty() {
            return Err(Error::Missing("firstKklxdm".into()));
        }
        Ok(())
    }

    /// 获取选课基本参数，每次选课只需要执行一次
    pub async fn init(&mut self) -> R {
        info!("正在获取选课基本参数...");

        let index_doc = self
            .get(def::SELECT_COURSE_HTML_URL)?
            .send()
            .await?
            .doc()
            .await?;

        self.stores.clear();
        for item in index_doc.select(&def::S_INPUT_HIDDENT) {
            let name = item.attr("name").unwrap_or("");
            let value = item.attr("value").unwrap_or("");
            self.store(name, value);
        }
        self.init_first_tab()?;

        #[derive(Serialize, Debug)]
        struct DisplayRequestData<'a> {
            xkkz_id: &'a str,
            kklxdm: &'a str,
            xszxzt: &'a str,
            njdm_id: &'a str,
            zyh_id: &'a str,
            kspage: &'a str,
            jspage: &'a str,
        }

        let display_data = DisplayRequestData {
            xkkz_id: self.use_store("xkkz_id"),
            kklxdm: self.use_store("kklxdm"),
            xszxzt: self.use_store("xszxzt"),
            njdm_id: self.use_store("njdm_id"),
            zyh_id: self.use_store("zyh_id"),
            kspage: "0",
            jspage: "0",
        };

        let display_doc = self
            .post(def::SELECT_COURSE_DISPLAY_URL)?
            .form(&display_data)
            .send()
            .await?
            .doc()
            .await?;

        for item in display_doc.select(&def::S_INPUT_HIDDENT) {
            let name = item.attr("name").unwrap_or("");
            let value = item.attr("value").unwrap_or("");
            self.store(name, value);
        }

        info!("选课基本参数获取成功");

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_tab_populates_active_fields() {
        let mut client = Client::new();
        client.store("xkkz_id", "");
        client.store("kklxdm", "");
        client.store("firstXkkzId", "round");
        client.store("firstKklxdm", "10");
        client.store("firstKklxmc", "通识选修课");
        client.store("firstNjdmId", "2025");
        client.store("firstZyhId", "major");

        client.init_first_tab().unwrap();

        assert_eq!(client.use_store("xkkz_id"), "round");
        assert_eq!(client.use_store("kklxdm"), "10");
        assert_eq!(client.use_store("kklxmc"), "通识选修课");
        assert_eq!(client.use_store("njdm_id"), "2025");
        assert_eq!(client.use_store("zyh_id"), "major");
    }

    #[test]
    fn empty_first_round_is_not_ready() {
        let mut client = Client::new();
        client.store("firstXkkzId", "");
        assert!(matches!(client.init_first_tab(), Err(Error::NotyetStarted)));
    }
}
