use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceIdentifier {
    pub id: String,
    pub resource_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct ResourceMapper {
    map: HashMap<String, HashMap<String, Value>>,
}

impl ResourceMapper {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_response(body: &Value) -> Self {
        let mut mapper = Self::new();
        if let Some(resources) = body.get("resources").and_then(Value::as_object) {
            mapper.add_resource_map(resources);
        }
        mapper
    }

    pub fn add_resource_map(&mut self, resources: &serde_json::Map<String, Value>) {
        for (res_type, by_id) in resources {
            let Some(id_map) = by_id.as_object() else {
                continue;
            };
            let entry = self.map.entry(res_type.clone()).or_default();
            for (id, val) in id_map {
                match (entry.get_mut(id), val) {
                    (Some(Value::Object(existing)), Value::Object(incoming)) => {
                        for (k, v) in incoming {
                            existing.insert(k.clone(), v.clone());
                        }
                    }
                    _ => {
                        entry.insert(id.clone(), val.clone());
                    }
                }
            }
        }
    }

    pub fn resource(&self, id: &str, resource_type: &str) -> Option<&Value> {
        self.map.get(resource_type)?.get(id)
    }

    pub fn resources(&self, identifiers: &[ResourceIdentifier]) -> Vec<&Value> {
        identifiers
            .iter()
            .filter_map(|ident| self.resource(&ident.id, &ident.resource_type))
            .collect()
    }

    pub fn resources_for_type(&self, resource_type: &str) -> Vec<&Value> {
        self.map
            .get(resource_type)
            .map(|m| m.values().collect())
            .unwrap_or_default()
    }

    pub fn related(&self, parent: &Value, relationship: &str) -> Vec<&Value> {
        let Some(data) = parent
            .get("relationships")
            .and_then(|r| r.get(relationship))
            .and_then(|r| r.get("data"))
            .and_then(Value::as_array)
        else {
            return Vec::new();
        };

        data.iter()
            .filter_map(|item| {
                let id = item.get("id").and_then(Value::as_str)?;
                let kind = item.get("type").and_then(Value::as_str)?;
                self.resource(id, kind)
            })
            .collect()
    }
}

pub fn extract_data_identifiers(body: &Value) -> Vec<ResourceIdentifier> {
    let Some(arr) = body.get("data").and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            Some(ResourceIdentifier {
                id: item.get("id")?.as_str()?.to_owned(),
                resource_type: item.get("type")?.as_str()?.to_owned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolves_format_resources_map_and_relationships() {
        let body = json!({
            "data": [{ "id": "123", "type": "albums" }],
            "resources": {
                "albums": {
                    "123": {
                        "id": "123",
                        "type": "albums",
                        "attributes": { "name": "Discovery", "artistName": "Daft Punk" },
                        "relationships": {
                            "tracks": {
                                "data": [{ "id": "t1", "type": "songs" }]
                            }
                        }
                    }
                },
                "songs": {
                    "t1": {
                        "id": "t1",
                        "type": "songs",
                        "attributes": { "name": "One More Time", "durationInMillis": 320000 }
                    }
                }
            }
        });

        let mapper = ResourceMapper::from_response(&body);
        let ids = extract_data_identifiers(&body);
        assert_eq!(ids.len(), 1);
        let album = mapper.resource(&ids[0].id, &ids[0].resource_type).unwrap();
        assert_eq!(album["attributes"]["name"], "Discovery");

        let tracks = mapper.related(album, "tracks");
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0]["attributes"]["name"], "One More Time");
    }

    #[test]
    fn add_resource_map_shallow_merges_existing_entries() {
        let mut mapper = ResourceMapper::from_response(&json!({
            "resources": {
                "albums": {
                    "123": {
                        "id": "123",
                        "type": "albums",
                        "attributes": { "name": "Discovery" },
                        "relationships": { "tracks": { "data": [{ "id": "t1", "type": "songs" }] } }
                    }
                }
            }
        }));
        let second = json!({
            "albums": {
                "123": {
                    "id": "123",
                    "type": "albums",
                    "views": { "appears-on": { "data": [] } }
                }
            }
        });
        mapper.add_resource_map(second.as_object().unwrap());

        let merged = mapper.resource("123", "albums").unwrap();
        assert_eq!(merged["attributes"]["name"], "Discovery");
        assert!(
            merged.get("relationships").is_some(),
            "existing relationships must be preserved"
        );
        assert!(
            merged.get("views").is_some(),
            "incoming views must be merged"
        );
    }
}
