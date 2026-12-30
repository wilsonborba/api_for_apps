"""Read-only source fixtures prove additions, changes, removals and absent-service reporting."""
import unittest,tempfile,pathlib,subprocess,json,shutil,sys,ast,re
from unittest.mock import patch
ROOT=pathlib.Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:sys.path.insert(0,str(ROOT))
class DiscoveryTests(unittest.TestCase):
 def test_fixture_route_lifecycle(self):
  # Run a copy of the generator so tests never modify central production contracts.
  with tempfile.TemporaryDirectory(prefix='asodya-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True);shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py')
   shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for f in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/f,root/'src/core'/f)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json');repo=root/'domain_api';repo.mkdir();route=repo/'routes.py'
   def generate():
    command=['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)]
    result=subprocess.run(command,capture_output=True,text=True)
    if result.returncode:
     raise AssertionError(
      f'generator failed with exit code {result.returncode}\n'
      f'command: {command!r}\n'
      f'stdout:\n{result.stdout}\n'
      f'stderr:\n{result.stderr}'
     )
    artifact=root/'src/presentation/assets/openapi.json'
    if not artifact.is_file():
     raise AssertionError(f'generator succeeded without creating {artifact}')
    try:
     return json.loads(artifact.read_text())
    except json.JSONDecodeError as exc:
     raise AssertionError(f'generator produced invalid OpenAPI JSON at {artifact}: {exc}') from exc
   annotations=root/'annotations_api/lib/presentation';annotations.mkdir(parents=True);(annotations/'mod.rs').write_text('pub fn router() { Router::new().route("/health", get(health)).route("/instant/{code}", get(read).put(create)) }')
   annotations_domain=root/'annotations_api/lib/domain';annotations_domain.mkdir(parents=True)
   # Source-backed model from accepted annotations_api source: lib/domain/rooms.rs::Create.
   (annotations_domain/'rooms.rs').write_text('''#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Create {
 pub schema_version: i64,
 pub document: Value,
}
''')
   cert=root/'certifications_api/lib/presentation';cert.mkdir(parents=True);(cert/'mod.rs').write_text('pub fn router() { Router::new().route("/ready", get(ready)).route("/studies/prepared", post(prepared)) }')
   route.write_text('from fastapi import APIRouter\nfrom pydantic import BaseModel\nclass FixtureRequest(BaseModel):\n title: str\nr=APIRouter(prefix="/fixture")\n@r.get("/one")\ndef one(q: str):\n return {"answer":q}\n@r.post("/typed")\ndef typed(payload: FixtureRequest):\n return {"ok": True}\n');v=generate();self.assertEqual(v['paths']['/apps/annotations/v1/instant/{code}']['put']['security'],[]);self.assertIn('/apps/annotations/v1/health',v['paths']);self.assertIn('/apps/certifications/v1/studies/prepared',v['paths']);self.assertIn('/apps/domain/v1/fixture/one',v['paths']);self.assertIn('requestBody',v['paths']['/apps/domain/v1/fixture/typed']['post'])
   create_schema=v['components']['schemas']['AnnotationsCreate'];self.assertEqual(create_schema['required'],['schema_version','document']);self.assertFalse(create_schema['additionalProperties'])
   offline=root/'domain-offline';repo.rename(offline);cached=generate();self.assertIn('/apps/domain/v1/fixture/one',cached['paths']);offline.rename(repo)
   route.write_text(route.read_text().replace('/one','/two'));v=generate();self.assertNotIn('/apps/domain/v1/fixture/one',v['paths']);self.assertIn('/apps/domain/v1/fixture/two',v['paths'])
   route.unlink();v=generate();self.assertNotIn('/apps/domain/v1/fixture/two',v['paths'])

class AnnotationsAppDownloadContractTests(unittest.TestCase):
 def test_release_metadata_and_artifact_get_head_contracts(self):
  with tempfile.TemporaryDirectory(prefix='annotations-download-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for f in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/f,root/'src/core'/f)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   routes=root/'annotations_api/lib/presentation';routes.mkdir(parents=True)
   route_source='''pub fn routes() -> Router<App> {
 Router::new()
  .route("/downloads/android", get(android_metadata))
  .route("/downloads/android/apk", get(android_download).head(android_download))
  .route("/downloads/linux-x64", get(linux_metadata))
  .route("/downloads/linux-x64/tar.gz", get(linux_download).head(linux_download))
}
'''
   (routes/'mod.rs').write_text(route_source)
   result=subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],capture_output=True,text=True)
   self.assertEqual(result.returncode,0,result.stderr)
   spec=json.loads((root/'src/presentation/assets/openapi.json').read_text());paths=spec['paths'];prefix='/apps/annotations/v1'
   for suffix in ('/downloads/android','/downloads/linux-x64'):
    schema=paths[prefix+suffix]['get']['responses']['200']['content']['application/json']['schema']
    self.assertEqual(schema['required'],['available','version','filename','size_bytes','sha256','download_path'])
    self.assertEqual(set(schema['properties']),set(schema['required']))
    for field in ('version','filename','size_bytes','sha256'):self.assertEqual(schema['properties'][field]['type'][-1],'null')
   for suffix,media in (('/downloads/android/apk','application/vnd.android.package-archive'),('/downloads/linux-x64/tar.gz','application/gzip')):
    operations=paths[prefix+suffix];self.assertEqual(set(operations),{'get','head'})
    for method,operation in operations.items():
     response=operation['responses']['200'];self.assertEqual(response['headers']['Accept-Ranges']['schema']['example'],'bytes')
     self.assertIn('ETag',response['headers']);self.assertIn('Content-Length',response['headers'])
     range_header=next(p for p in operation['parameters'] if p['name']=='Range' and p['in']=='header')
     self.assertFalse(range_header['required'])
     self.assertIn('206',operation['responses']);self.assertIn('416',operation['responses'])
     self.assertIn('Content-Range',operation['responses']['206']['headers'])
     if method=='get':self.assertEqual(response['content'][media]['schema']['format'],'binary')
     else:self.assertNotIn('content',response)


class ReportsSyncSchemaDiscoveryTests(unittest.TestCase):
 def test_internally_tagged_enum_and_flattened_response(self):
  with tempfile.TemporaryDirectory(prefix='reports-sync-schema-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'engine/src/domain').mkdir(parents=True);(root/'engine/src/presentation/api').mkdir(parents=True)
   (root/'engine/src/domain/aggregate_sync.rs').write_text('''#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, ToSchema)]
pub struct AggregateSourceCounts {
 pub domain_projects: usize,
 pub domain_language_rows: usize,
 pub wilson_skill_groups: usize,
 pub wilson_visible_certifications: usize,
 pub emitted_rows: usize,
}
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AggregateSyncStatus {
 pub enabled: bool,
 pub project: Option<String>,
 pub interval_minutes: u64,
 pub running: bool,
 pub last_attempt_at: Option<String>,
 pub last_success_at: Option<String>,
 pub source_observed_at: Option<String>,
 pub last_status: String,
 pub last_snapshot_id: Option<String>,
 pub last_snapshot_order: Option<i64>,
 pub last_lineage_digest: Option<String>,
 pub last_source_counts: Option<AggregateSourceCounts>,
 pub last_error: Option<String>,
 pub stale: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum AggregateSyncResult {
 Published {
  snapshot_id: String,
  snapshot_order: i64,
  lineage_digest: String,
  records_written: usize,
  counts: AggregateSourceCounts,
 },
 Unchanged {
  snapshot_id: Option<String>,
  snapshot_order: Option<i64>,
  lineage_digest: String,
  counts: AggregateSourceCounts,
 },
 SkippedBusy {
  reason: String,
 },
}
''')
   (root/'engine/src/presentation/api/admin.rs').write_text('''pub struct AggregateSyncResponse {
 #[serde(flatten)]
 pub result: crate::domain::aggregate_sync::AggregateSyncResult,
 pub status: crate::domain::aggregate_sync::AggregateSyncStatus,
}
''')
   tree=ast.parse((ROOT/'scripts/generate_docs.py').read_text())
   selected=[node for node in tree.body if isinstance(node,(ast.FunctionDef,ast.AsyncFunctionDef)) and node.name in {'rust_schema','rust_block','rust_field_rows','rust_models','example'}]
   self.assertEqual({node.name for node in selected},{'rust_schema','rust_block','rust_field_rows','rust_models','example'})
   namespace={'re':re,'components':{}}
   exec(compile(ast.Module(body=selected,type_ignores=[]),str(ROOT/'scripts/generate_docs.py'),'exec'),namespace)
   namespace['rust_models'](root)
   models=namespace['components']
   enum=models['AggregateSyncResult']
   variants=enum['oneOf']
   self.assertEqual(enum['discriminator'],{'propertyName':'outcome'})
   self.assertEqual([v['properties']['outcome']['enum'][0] for v in variants],['published','unchanged','skipped_busy'])
   response=models['AggregateSyncResponse']
   self.assertNotIn('result',response.get('properties',{}))
   self.assertEqual(len(response['oneOf']),3)
   for variant in response['oneOf']:
    self.assertIn('status',variant['properties'])
    self.assertIn('outcome',variant['required'])
    self.assertIn('status',variant['required'])
   published,unchanged,skipped=variants
   self.assertEqual(published['properties']['snapshot_id'],{'type':'string'})
   self.assertEqual(published['properties']['snapshot_order'],{'type':'integer'})
   self.assertEqual(published['properties']['records_written'],{'type':'integer'})
   self.assertEqual(published['properties']['counts'],{'$ref':'#/components/schemas/AggregateSourceCounts'})
   self.assertEqual(unchanged['properties']['snapshot_id'],{'anyOf':[{'type':'string'},{'type':'null'}]})
   self.assertEqual(unchanged['properties']['snapshot_order'],{'anyOf':[{'type':'integer'},{'type':'null'}]})
   self.assertEqual(skipped['properties']['reason'],{'type':'string'})
   status=models['AggregateSyncStatus']
   self.assertEqual(status['properties']['last_source_counts'],{'anyOf':[{'$ref':'#/components/schemas/AggregateSourceCounts'},{'type':'null'}]})
   sample=namespace['example']({'$ref':'#/components/schemas/AggregateSyncResponse'})
   self.assertEqual(sample['outcome'],'published')
   self.assertEqual(sample['snapshot_id'],'example')
   self.assertEqual(sample['snapshot_order'],1)
   self.assertEqual(sample['counts']['domain_projects'],1)
   self.assertEqual(sample['status']['stale'],True)

class CortexRustDiscoveryTests(unittest.TestCase):
 def test_group_page_default_and_final_override_400(self):
  with tempfile.TemporaryDirectory(prefix='cortex-group-page-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for name in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/name,root/'src/core'/name)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   overrides=json.loads((ROOT/'src/presentation/assets/descriptions.json').read_text())
   shutil.copy(ROOT/'src/presentation/assets/descriptions.json',root/'src/presentation/assets/descriptions.json')
   repo=root/'cortex_api';(repo/'src/presentation').mkdir(parents=True);(repo/'src/domain/models').mkdir(parents=True)
   (repo/'src/main.rs').write_text('fn main() { cortex_api::presentation::memory_graph::router(state); }')
   (repo/'src/domain/models/memory_overview.rs').write_text('''#[derive(Deserialize)]
pub struct ItemsQuery {
 pub app_id: String,
 #[serde(default)]
 pub group_page: bool,
}
#[derive(Deserialize)]
pub struct CustomDefaultQuery {
 #[serde(default = "enabled_by_default")]
 pub enabled: bool,
}
''')
   (repo/'src/presentation/memory_graph.rs').write_text('''pub fn router() { Router::new().route("/memory-graph/items", get(items)); }
async fn items(Query(query): Query<ItemsQuery>) -> Response { response() }
''')
   subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],check=True,capture_output=True)
   doc=json.loads((root/'src/presentation/assets/openapi.json').read_text())
   op=doc['paths']['/apps/cortex/v1/memory-graph/items']['get']
   group_page=next(p for p in op['parameters'] if p['name']=='group_page')
   self.assertEqual(group_page['in'],'query');self.assertFalse(group_page['required'])
   self.assertEqual(group_page['schema'],{'type':'boolean','default':False})
   self.assertTrue(next(p for p in op['parameters'] if p['name']=='app_id')['required'])
   custom=doc['components']['schemas']['Cortex_src_domain_models_memory_overview_CustomDefaultQuery']['properties']['enabled']
   self.assertEqual(custom['type'],'boolean');self.assertNotIn('default',custom)
   expected=overrides['GET /apps/cortex/v1/memory-graph/items']['responses']
   self.assertEqual(op['responses']['200'],expected['200'])
   self.assertEqual(op['responses']['403'],expected['403'])
   self.assertEqual(op['responses']['503'],expected['503'])
   bad=op['responses']['400']
   self.assertIn('nonempty group_id',bad['description']);self.assertIn('Malformed or mismatched',bad['description'])
   schema=bad['content']['application/json']['schema']
   self.assertEqual(schema['required'],['message','data'])
   self.assertEqual(schema['properties']['data']['properties']['error_number'],{'type':'integer','enum':[1003]})
   self.assertIn('group_page',op['description'])

 def test_cortex_rust_route_and_model_lifecycle(self):
  with tempfile.TemporaryDirectory(prefix='cortex-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for name in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/name,root/'src/core'/name)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   repo=root/'cortex_api';(repo/'src/presentation').mkdir(parents=True);(repo/'src/domain/models').mkdir(parents=True)
   (repo/'src/main.rs').write_text('fn main() { cortex_api::presentation::chat_inputs::router(state); }')
   route=repo/'src/presentation/chat_inputs.rs';models=repo/'src/domain/models/chat.rs'
   shutil.copy(ROOT/'src/presentation/assets/descriptions.json',root/'src/presentation/assets/descriptions.json')
   # The worker is a separate LAN binary, not part of the public Cortex router.
   (repo/'src/presentation/file_worker.rs').write_text('fn router() { Router::new().route("/worker-only", post(job)) }')
   models.write_text('''#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewChat {
 pub app_id: String,
 #[serde(default = "web_origin")]
 pub chat_origin: ChatOrigin,
 #[serde(rename = "type")]
 pub kind: PersonaType,
 #[serde(default)]
 pub stream: bool,
 pub note: Option<String>,
}
#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ChatOrigin { #[default] Web, Cli, }
fn web_origin() -> ChatOrigin { ChatOrigin::Web }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListQuery {
 #[serde(default = "web_origin")]
 pub chat_origin: ChatOrigin,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageQuery {
 #[serde(default = "web_origin")]
 pub chat_origin: ChatOrigin,
 pub limit: Option<u32>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginQuery {
 #[serde(default = "web_origin")]
 pub chat_origin: ChatOrigin,
}
#[derive(Deserialize)]
pub struct NextInput { pub text: String, }
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PersonaType { Person, Bot, }
''')
   (repo/'src/domain/models/tools.rs').write_text('''#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolName { ViewFile, RunCommand, }
''')
   route.write_text('''use crate::domain::models::tools::ToolName;
#[cfg(test)]
mod test_routes { fn router() { Router::new().route("/test-only", get(fake)); } }
pub fn router() { Router::new().route("/chats", get(list).post(create)).route("/chats/{session_id}", get(page)).route("/chats/{session_id}/inputs", post(next)).route("/models", get(|| async { value() }))
 .route("/chats/{session_id}/outputs/{output_id}/tool-results", post(tool_result))
 .route("/chats/{session_id}/outputs/{output_id}/tool-progress", post(tool_progress)) }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolResultBody { call_id: Uuid, name: ToolName, result: ToolResultValue, }
#[derive(Deserialize)]
#[serde(untagged)]
enum ToolResultValue { Output(ToolOutputValue), ContextRequired(ToolContextRequiredValue), }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolOutputValue { output: String, }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolContextRequiredValue { context_required: ContextRequiredValue, }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ContextRequiredValue { workspace_context_file_id: Uuid, action_digest: String, }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolProgressBody { call_id: Uuid, name: String, }
async fn create(Json(body): Json<NewChat>) -> Response { response() }
async fn list(Query(query): Query<ListQuery>) -> Response { response() }
async fn page(Path(session_id): Path<Uuid>, Query(query): Query<PageQuery>) -> Response { response() }
async fn next(Path(session_id): Path<Uuid>, Query(query): Query<OriginQuery>, Json(body): Json<NextInput>) -> Response { response() }
async fn tool_result(Json(body): Json<ToolResultBody>) -> Response { Envelope::new("Tool result accepted", json!({"call_id":body.call_id})) }
async fn tool_progress(Json(body): Json<ToolProgressBody>) -> Response { Envelope::new("Tool progress accepted", json!({"call_id":body.call_id})) }
''')
   def generate():
    subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],check=True,capture_output=True)
    return json.loads((root/'src/presentation/assets/openapi.json').read_text())
   doc=generate();op=doc['paths']['/apps/cortex/v1/chats']['post'];ref=op['requestBody']['content']['application/json']['schema']['$ref'];model=doc['components']['schemas'][ref.rsplit('/',1)[-1]]
   self.assertEqual(model['required'],['app_id','type']);self.assertFalse(model['additionalProperties']);self.assertIn('stream',model['properties']);self.assertNotIn('kind',model['properties'])
   origin_ref=model['properties']['chat_origin']['$ref'].rsplit('/',1)[-1]
   self.assertEqual(doc['components']['schemas'][origin_ref]['enum'],['web','cli'])
   self.assertEqual(doc['components']['schemas'][origin_ref]['default'],'web')
   listing=doc['paths']['/apps/cortex/v1/chats']['get']
   list_origin=next(param for param in listing['parameters'] if param['name']=='chat_origin')
   self.assertEqual(list_origin['schema']['$ref'],'#/components/schemas/'+origin_ref);self.assertFalse(list_origin['required'])
   page=doc['paths']['/apps/cortex/v1/chats/{session_id}']['get']
   page_origin=next(param for param in page['parameters'] if param['name']=='chat_origin')
   self.assertEqual(page_origin['schema']['$ref'],'#/components/schemas/'+origin_ref)
   next_input=doc['paths']['/apps/cortex/v1/chats/{session_id}/inputs']['post']
   next_origin=next(param for param in next_input['parameters'] if param['name']=='chat_origin')
   self.assertEqual(next_origin['schema']['$ref'],'#/components/schemas/'+origin_ref)
   next_body=doc['components']['schemas'][next_input['requestBody']['content']['application/json']['schema']['$ref'].rsplit('/',1)[-1]]
   self.assertNotIn('chat_origin',next_body['properties'])
   enum=doc['components']['schemas'][model['properties']['type']['$ref'].rsplit('/',1)[-1]];self.assertEqual(enum['enum'],['person','bot'])
   self.assertIn('/apps/cortex/v1/models',doc['paths']);self.assertNotIn('/apps/cortex/v1/worker-only',doc['paths']);self.assertNotIn('/apps/cortex/v1/test-only',doc['paths']);self.assertIn('x-discovery-gaps',op)
   result_path='/apps/cortex/v1/chats/{session_id}/outputs/{output_id}/tool-results'
   result_op=doc['paths'][result_path]['post']
   result_body=result_op['requestBody']['content']['application/json']['schema']
   self.assertFalse(result_body['additionalProperties'])
   self.assertEqual(result_body['properties']['result']['oneOf'][0]['properties']['output']['x-max-utf8-bytes'],32768)
   variants=result_body['properties']['result']['oneOf']
   self.assertEqual(len(variants),2)
   self.assertEqual(variants[0]['required'],['output'])
   self.assertEqual(variants[1]['required'],['context_required'])
   context=variants[1]['properties']['context_required']
   self.assertEqual(context['required'],['workspace_context_file_id','action_digest'])
   result_data=result_op['responses']['202']['content']['application/json']['schema']['properties']['data']
   self.assertEqual(len(result_data['oneOf']),2)
   self.assertIn('context_digest',result_data['oneOf'][1]['required'])
   progress_path='/apps/cortex/v1/chats/{session_id}/outputs/{output_id}/tool-progress'
   progress=doc['paths'][progress_path]['post']
   for path in (result_path,progress_path):
    self.assertNotIn('chat_origin',[param['name'] for param in doc['paths'][path].get('post',{}).get('parameters',[])])
   progress_body_ref=progress['requestBody']['content']['application/json']['schema']['$ref'].rsplit('/',1)[-1]
   progress_body=doc['components']['schemas'][progress_body_ref]
   self.assertFalse(progress_body['additionalProperties'])
   self.assertIn('call_id',progress_body['required'])
   progress_data=progress['responses']['200']['content']['application/json']['schema']['properties']['data']
   self.assertEqual(progress_data['properties']['state']['enum'],['awaiting_approval','running'])
   self.assertEqual(progress_data['properties']['remaining_ms']['minimum'],1)
   self.assertEqual(progress.get('x-discovery-gaps',[]),[])
   models.write_text(models.read_text().replace(' pub app_id: String,',' pub app_id: String,\n pub question: String,'))
   route.write_text(route.read_text().replace('"/chats"','"/questions"'))
   doc=generate();self.assertNotIn('/apps/cortex/v1/chats',doc['paths']);self.assertIn('/apps/cortex/v1/questions',doc['paths']);self.assertIn('question',doc['components']['schemas'][ref.rsplit('/',1)[-1]]['required'])
   offline=root/'cortex-offline';repo.rename(offline);cached=generate();self.assertIn('/apps/cortex/v1/questions',cached['paths']);offline.rename(repo)
   route.unlink();doc=generate();self.assertNotIn('/apps/cortex/v1/questions',doc['paths'])

 def test_android_download_routes_include_source_backed_head_contracts(self):
  with tempfile.TemporaryDirectory(prefix='cortex-android-download-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for name in ['apps.json','defaults.json']:shutil.copy(ROOT/'src/core'/name,root/'src/core'/name)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   shutil.copy(ROOT/'src/presentation/assets/descriptions.json',root/'src/presentation/assets/descriptions.json')
   defaults=root/'src/core/defaults.json';cfg=json.loads(defaults.read_text());public=cfg.setdefault('PUBLIC_PROXY_ROUTES',{}).setdefault('cortex',{})
   for method in ['GET','HEAD','OPTIONS']:public[method]=['/downloads/android','/downloads/android/apk']
   defaults.write_text(json.dumps(cfg,indent=2)+'\n')
   repo=root/'cortex_api';(repo/'src/presentation').mkdir(parents=True);(repo/'src/domain/models').mkdir(parents=True)
   (repo/'src/main.rs').write_text('fn main() { cortex_api::presentation::android_downloads::router(state); }')
   (repo/'src/presentation/response.rs').write_text('''#[derive(Serialize)]
pub struct ErrorData { pub error_number: u16, }
''')
   (repo/'src/presentation/android_downloads.rs').write_text('''#[derive(Serialize)]
pub struct AndroidAvailabilityData {
 pub available: bool,
 pub version: Option<String>,
 pub filename: Option<String>,
 pub size_bytes: Option<u64>,
 pub sha256: Option<String>,
 pub download_path: &'static str,
}
pub fn router() -> Router {
 Router::new()
  .route("/downloads/android", get(availability))
  .route("/downloads/android/apk", get(download_apk))
}
async fn availability() -> Response { response() }
async fn download_apk() -> Response { response() }
''')
   subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],check=True,capture_output=True)
   doc=json.loads((root/'src/presentation/assets/openapi.json').read_text());paths=doc['paths']
   base='/apps/cortex/v1/downloads/android';apk=base+'/apk'
   for path in [base,apk]:
    for method in ['get','head']:
     self.assertIn(method,paths[path]);self.assertEqual(paths[path][method]['x-access-level'],'public');self.assertEqual(paths[path][method]['security'],[])
   data_ref=paths[base]['get']['responses']['200']['content']['application/json']['schema']['properties']['data']['$ref']
   self.assertIn(data_ref.rsplit('/',1)[-1],doc['components']['schemas'])
   self.assertIn('sanitized configured public release filename',paths[base]['get']['responses']['200']['description'])
   self.assertIn('application/vnd.android.package-archive',paths[apk]['get']['responses']['200']['content'])
   for method in ['get','head']:
    filename_description=paths[apk][method]['responses']['200']['headers']['Content-Disposition']['description']
    self.assertIn('configured public release filename',filename_description)
    self.assertIn('cortex-android.apk',filename_description)
    self.assertNotIn('supplied by the stored artifact',filename_description)
   self.assertNotIn('content',paths[base]['head']['responses']['200']);self.assertNotIn('content',paths[apk]['head']['responses']['200'])
   self.assertEqual(set(paths[apk]['get']['responses']) & {'404','503'},{'404','503'})
   availability=doc['components']['schemas'][data_ref.rsplit('/',1)[-1]]
   self.assertEqual(set(availability['required']),{'available','version','filename','size_bytes','sha256','download_path'})
   for field in ('version','filename','size_bytes','sha256'):
    self.assertIn({'type':'null'},availability['properties'][field]['anyOf'])
   error_schema={'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':{'$ref':'#/components/schemas/Cortex_src_presentation_response_ErrorData'}}}
   for path,statuses in ((base,['503']),(apk,['404','503'])):
    for status in statuses:
     self.assertEqual(paths[path]['get']['responses'][status]['content']['application/json']['schema'],error_schema)
   for path in (base,apk):
    for response in paths[path]['head']['responses'].values():
     self.assertNotIn('content',response)

 def test_cortex_app_router_composition_and_remote_sse(self):
  with tempfile.TemporaryDirectory(prefix='cortex-app-router-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for name in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/name,root/'src/core'/name)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   repo=root/'cortex_api';(repo/'src/presentation').mkdir(parents=True);(repo/'src/domain/models').mkdir(parents=True)
   (repo/'src/main.rs').write_text('fn main() { cortex_api::presentation::app_router(services); }')
   (repo/'src/presentation/mod.rs').write_text('pub fn app_router(s: S) -> Router { Router::new().merge(remote_cli::routes(s.remote)) }')
   (repo/'src/presentation/remote_cli.rs').write_text('pub fn routes(s: S) -> Router { Router::new().route("/remote/sessions/{id}/commands", get(cli_commands_sse)) }')
   subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],check=True,capture_output=True)
   doc=json.loads((root/'src/presentation/assets/openapi.json').read_text())
   op=doc['paths']['/apps/cortex/v1/remote/sessions/{id}/commands']['get']
   self.assertIn('text/event-stream',op['responses']['200']['content'])
   self.assertNotIn('x-discovery-gaps',op)

 def test_certifications_contracts_and_portable_discovery(self):
  with tempfile.TemporaryDirectory(prefix='cert-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for name in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/name,root/'src/core'/name)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   repo=root/'certifications_api';(repo/'lib/presentation').mkdir(parents=True);(repo/'lib/domain').mkdir(parents=True)
   (repo/'lib/presentation/mod.rs').write_text('''pub fn routes() {
 Router::new()
  .route("/studies", get(list_studies).post(create_study))
  .route("/studies/prepared", post(create_prepared))
  .route("/studies/{study_id}/draft-adoption", post(adopt_draft))
  .route("/studies/{study_id}/finalization", post(finalize))
  .route("/studies/{study_id}/questions", get(questions))
  .route("/studies/{study_id}/questions/{question_id}", get(question))
  .route("/studies/{study_id}/questions/{question_id}/answer-reveal", post(reveal))
  .route("/studies/{study_id}", get(study_detail))
  .route("/studies/{study_id}/sources", post(add_source))
  .route("/quizzes/{quiz_id}/statistics", get(get_quiz_statistics))
  .route("/quizzes/{quiz_id}/summary", get(get_my_quiz_summary))
  .route("/attempts", get(list_my_attempts))
  .route("/studies/{study_id}/questions/{question_id}/visuals", post(upload_visual))
  .route("/attempts/{attempt_id}/question_versions/{question_version_id}/visuals/{visual_id}", get(get_attempt_question_visual))
}''')
   (repo/'lib/domain/visuals.rs').write_text('''pub struct QuestionVisual {
    pub id: String,
    #[serde(skip_serializing)]
    pub fsm_ref: String,
    pub mime_type: String,
    pub created_at: i64,
}
pub struct UploadVisualReceipt {
    pub id: String,
    pub mime_type: String,
    pub created_at: i64,
    pub prepared_question_version_id: String,
    pub result_question_version_id: String,
    pub result_quiz_version_id: String,
}
pub struct AttemptVisualReference {
    pub id: String,
    pub mime_type: String,
    pub created_at: i64,
}
pub struct TakingQuestion {
    pub question_id: String,
    pub question_version_id: String,
    pub language: String,
    pub origin: String,
    pub prompt: String,
    pub alternatives: Value,
    pub selected_option_id: Option<String>,
    pub visuals: Vec<AttemptVisualReference>,
}
pub struct ReviewedQuestion {
    pub question_id: String,
    pub question_version_id: String,
    pub language: String,
    pub origin: String,
    pub prompt: String,
    pub alternatives: Value,
    pub selected_option_id: Option<String>,
    pub correct_id: String,
    pub is_correct: bool,
    pub explanation: String,
    pub citation_ref: String,
    pub visuals: Vec<AttemptVisualReference>,
}
''')
   (repo/'lib/domain/studies.rs').write_text('''pub struct PreparedStudyConfig {
    pub language: String,
    pub count: i64,
}
pub struct UploadSourceBody {
    pub kind: Option<String>,
    pub filename: String,
    pub mime_type: String,
    pub content_text: Option<String>,
    pub external_ref: Option<String>,
    pub fsm_ref: Option<String>,
    pub size_bytes: Option<i64>,
    pub is_restricted: bool,
}
pub struct PreparedStudyInput {
    pub title: String,
    pub description: String,
    pub config: Option<PreparedStudyConfig>,
}
pub struct StudyDetail {
    pub study: StudySummary,
    pub sources: Vec<SourceSummary>,
    pub quota: QuotaMeter,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<PreparedStudyConfig>,
}
pub struct AvailableStudyTag {
    pub slug: String,
    pub label: String,
}
pub struct StudyHistoryPage {
    pub items: Vec<StudySummary>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
    pub available_tags: Vec<AvailableStudyTag>,
}
pub struct PublicQuizStats {
    pub quiz_id: String,
    pub completed_attempt_count: i64,
}
pub struct OwnerQuizSummary {
    pub quiz_id: String,
    pub active_version_id: Option<String>,
    pub title: Option<String>,
    pub question_count: Option<i64>,
    pub subject: Option<String>,
}
pub struct AttemptHistoryItem {
    pub id: String,
    pub status: String,
}
pub struct AttemptHistoryPage {
    pub items: Vec<AttemptHistoryItem>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}
''')
   (repo/'lib/domain/lifecycle.rs').write_text('''pub struct StudyQuizLifecycle {
    pub quiz_lifecycle: String,
    pub quiz_version_id: Option<String>,
    pub can_edit: bool,
    pub can_finalize: bool,
    pub can_adopt_draft: bool,
    pub can_publish: bool,
    pub answer_knowledge_known: bool,
}
pub struct StudySummary {
    pub id: String,
    pub quiz_id: String,
    #[serde(flatten)]
    pub lifecycle: crate::domain::lifecycle::StudyQuizLifecycle,
}
pub struct QuizLifecycle {
    pub quiz_id: String,
    pub quiz_version_id: Option<String>,
    pub quiz_lifecycle: String,
    pub visibility: String,
    pub can_edit: bool,
    pub can_finalize: bool,
    pub can_adopt_draft: bool,
    pub can_publish: bool,
    pub answer_knowledge_known: bool,
}
#[serde(deny_unknown_fields)]
pub struct VersionDecision {
    pub expected_quiz_version_id: Option<String>,
}
#[serde(deny_unknown_fields)]
pub struct RevealAnswerInput {
    pub expected_version_id: String,
    pub acknowledge_practice_only: bool,
}
pub struct AuthorQuestionPreview {
    pub id: String,
    pub version_id: String,
    pub prompt: String,
    pub alternatives: Value,
}
pub struct AuthorQuestion {
    pub id: String,
    pub version_id: String,
    pub prompt: String,
    pub alternatives: Value,
    pub correct_id: String,
    pub explanation: String,
}
''')
   subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],check=True,capture_output=True)
   doc=json.loads((root/'src/presentation/assets/openapi.json').read_text())
   schemas=doc['components']['schemas']
   # Ordinary flattened capability structs are wire fields, never a nested lifecycle object.
   summary=schemas['Certifications_StudySummary']
   self.assertNotIn('lifecycle',summary['properties'])
   for key in ('quiz_lifecycle','quiz_version_id','can_edit','can_finalize','can_adopt_draft','can_publish','answer_knowledge_known'):
    self.assertIn(key,summary['properties'])
   self.assertEqual(schemas['Certifications_VersionDecision']['required'],['expected_quiz_version_id'])
   self.assertEqual(schemas['Certifications_VersionDecision']['properties']['expected_quiz_version_id']['type'],['string','null'])
   self.assertEqual(schemas['Certifications_RevealAnswerInput']['properties']['acknowledge_practice_only']['const'],True)
   preview=schemas['Certifications_AuthorQuestionPreview']['properties']
   self.assertNotIn('correct_id',preview);self.assertNotIn('explanation',preview)
   for suffix in ('draft-adoption','finalization'):
    op=doc['paths']['/apps/certifications/v1/studies/{study_id}/'+suffix]['post']
    self.assertEqual(op['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_VersionDecision')
    self.assertEqual(op['responses']['200']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_QuizLifecycle')
   reveal=doc['paths']['/apps/certifications/v1/studies/{study_id}/questions/{question_id}/answer-reveal']['post']
   self.assertEqual(reveal['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_RevealAnswerInput')
   self.assertIn('428',doc['paths']['/apps/certifications/v1/studies/{study_id}/questions/{question_id}']['get']['responses'])
   question_list=doc['paths']['/apps/certifications/v1/studies/{study_id}/questions']['get']
   self.assertIn('items',question_list['responses']['200']['content']['application/json']['schema']['properties'])
   self.assertEqual(question_list['parameters'][-1]['schema']['enum'],['preview'])
   # StudyDetail top-level config
   self.assertIn('Certifications_StudyDetail',schemas)
   self.assertIn('config',schemas['Certifications_StudyDetail']['properties'])
   self.assertIn('study',schemas['Certifications_StudyDetail']['properties'])
   self.assertIn('sources',schemas['Certifications_StudyDetail']['properties'])
   self.assertIn('quota',schemas['Certifications_StudyDetail']['properties'])
   # PreparedStudyInput and PreparedStudyConfig
   self.assertIn('Certifications_PreparedStudyConfig',schemas)
   self.assertIn('language',schemas['Certifications_PreparedStudyConfig']['properties'])
   self.assertIn('count',schemas['Certifications_PreparedStudyConfig']['properties'])
   self.assertIn('config',schemas['Certifications_PreparedStudyInput']['properties'])
   # StudyHistoryPage and AvailableStudyTag
   self.assertIn('Certifications_StudyHistoryPage',schemas)
   self.assertIn('Certifications_AvailableStudyTag',schemas)
   # OwnerQuizSummary and AttemptHistoryPage
   self.assertIn('Certifications_OwnerQuizSummary',schemas)
   self.assertIn('quiz_id',schemas['Certifications_OwnerQuizSummary']['properties'])
   self.assertIn('active_version_id',schemas['Certifications_OwnerQuizSummary']['properties'])
   self.assertIn('question_count',schemas['Certifications_OwnerQuizSummary']['properties'])
   self.assertIn('Certifications_AttemptHistoryPage',schemas)
   self.assertIn('items',schemas['Certifications_AttemptHistoryPage']['properties'])
   self.assertIn('total',schemas['Certifications_AttemptHistoryPage']['properties'])
   # /quizzes/{quiz_id}/summary is session-protected
   summary_op=doc['paths']['/apps/certifications/v1/quizzes/{quiz_id}/summary']['get']
   self.assertEqual(summary_op['x-access-level'],'session')
   self.assertEqual(summary_op['security'],[{'SessionCookie':[]}])
   self.assertEqual(summary_op['responses']['200']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_OwnerQuizSummary')
   # /attempts GET pagination and filter query parameters
   attempts_op=doc['paths']['/apps/certifications/v1/attempts']['get']
   attempts_params=[p['name'] for p in attempts_op['parameters']]
   for expected_param in ('limit','offset','q','started_from','started_to','quiz_id','tag','status'):
    self.assertIn(expected_param,attempts_params)
   self.assertEqual(attempts_op['x-access-level'],'session')
   self.assertEqual(attempts_op['responses']['200']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_AttemptHistoryPage')
   # /studies GET pagination query parameters
   studies_op=doc['paths']['/apps/certifications/v1/studies']['get']
   param_names=[p['name'] for p in studies_op['parameters']]
   for expected_param in ('limit','offset','q','created_from','created_to','status','quiz_id','tag'):
    self.assertIn(expected_param,param_names)
   self.assertEqual(studies_op['responses']['200']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_StudyHistoryPage')
   # /studies/{study_id}/sources POST dual request formats: multipart/form-data and application/json
   sources_op=doc['paths']['/apps/certifications/v1/studies/{study_id}/sources']['post']
   sources_content=sources_op['requestBody']['content']
   self.assertIn('multipart/form-data',sources_content)
   self.assertIn('application/json',sources_content)
   mp_schema=sources_content['multipart/form-data']['schema']
   self.assertEqual(mp_schema['required'],['file'])
   self.assertFalse(mp_schema.get('additionalProperties',True))
   self.assertIn('file',mp_schema['properties'])
   self.assertIn('filename',mp_schema['properties'])
   self.assertIn('mime_type',mp_schema['properties'])
   for prohibited in ('fsm_ref','is_restricted','kind','content_text','external_ref','size_bytes','selection_spec','selection_kind','owner_id','user_id','access_level','is_admin','role'):
    self.assertNotIn(prohibited,mp_schema['properties'])
   json_ref=sources_content['application/json']['schema']['$ref']
   self.assertEqual(json_ref,'#/components/schemas/Certifications_UploadSourceBody')
   self.assertIn('Certifications_UploadSourceBody',schemas)
   body_schema=schemas['Certifications_UploadSourceBody']
   self.assertEqual(body_schema['required'],['filename'])
   self.assertFalse(body_schema.get('additionalProperties',True))
   self.assertIn('kind',body_schema['properties'])
   self.assertNotIn('enum',body_schema['properties']['kind'])
   self.assertIn('reference',body_schema['properties']['kind']['description'].lower())
   self.assertIn('storage artifact',body_schema['properties']['fsm_ref']['description'].lower())
   self.assertIn('content_text',body_schema['properties'])
   self.assertIn('fsm_ref',body_schema['properties'])
   self.assertIn('external_ref',body_schema['properties'])
   self.assertIn('size_bytes',body_schema['properties'])
   self.assertIn('is_restricted',body_schema['properties'])
   # /quizzes/{quiz_id}/statistics uses optional authentication
   pub_stats=doc['paths']['/apps/certifications/v1/quizzes/{quiz_id}/statistics']['get']
   self.assertEqual(pub_stats['x-access-level'],'optional')
   self.assertEqual(pub_stats['security'],[{'SessionCookie':[]},{}])
   # Visual authoring and attempt visual models
   self.assertIn('Certifications_StudyDetail',schemas)
   self.assertIn('config',schemas['Certifications_StudyDetail']['properties'])
   self.assertNotIn('config',schemas['Certifications_StudyDetail'].get('required',[]))
   self.assertIn('Certifications_UploadVisualReceipt',schemas)
   self.assertEqual(schemas['Certifications_UploadVisualReceipt']['required'],['id','mime_type','created_at','prepared_question_version_id','result_question_version_id','result_quiz_version_id'])
   self.assertIn('Certifications_QuestionVisual',schemas)
   self.assertNotIn('fsm_ref',schemas['Certifications_QuestionVisual']['properties'])
   self.assertNotIn('fsm_ref',schemas['Certifications_QuestionVisual'].get('required',[]))
   self.assertEqual(schemas['Certifications_QuestionVisual']['required'],['id','mime_type','created_at'])
   self.assertIn('Certifications_AttemptVisualReference',schemas)
   self.assertEqual(schemas['Certifications_AttemptVisualReference']['required'],['id','mime_type','created_at'])
   self.assertEqual(schemas['Certifications_TakingQuestion']['properties']['visuals']['items']['$ref'],'#/components/schemas/Certifications_AttemptVisualReference')
   self.assertIn('visuals',schemas['Certifications_TakingQuestion']['required'])
   self.assertEqual(schemas['Certifications_ReviewedQuestion']['properties']['visuals']['items']['$ref'],'#/components/schemas/Certifications_AttemptVisualReference')
   self.assertIn('visuals',schemas['Certifications_ReviewedQuestion']['required'])
   # Upload visual response references UploadVisualReceipt
   up_vis=doc['paths']['/apps/certifications/v1/studies/{study_id}/questions/{question_id}/visuals']['post']
   self.assertEqual(up_vis['responses']['201']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_UploadVisualReceipt')
   # Pinned attempt visual endpoint
   att_vis=doc['paths']['/apps/certifications/v1/attempts/{attempt_id}/question_versions/{question_version_id}/visuals/{visual_id}']['get']
   self.assertEqual(att_vis['responses']['200']['headers']['Cache-Control']['schema']['example'],'private, no-store')
   self.assertEqual(att_vis['responses']['200']['headers']['X-Content-Type-Options']['schema']['example'],'nosniff')
   self.assertEqual(check_local_refs(doc),[])
   # Invalid workspace directory fails clearly
   res=subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root/'nonexistent-path')],capture_output=True,text=True)
   self.assertNotEqual(res.returncode,0)
   self.assertIn('Workspace directory not found',res.stderr+res.stdout)

def check_local_refs(doc):
 def find_all_refs(val):
  if isinstance(val,dict):
   for k,v in val.items():
    if k=='$ref':yield v
    else:yield from find_all_refs(v)
  elif isinstance(val,list):
   for item in val:yield from find_all_refs(item)
 schemas=doc.get('components',{}).get('schemas',{})
 dangling=[]
 for ref in sorted(set(find_all_refs(doc))):
  if ref.startswith('#/components/schemas/'):
   name=ref[len('#/components/schemas/'):]
   if name not in schemas:dangling.append(ref)
 return dangling

class IntegrityTests(unittest.TestCase):
 def test_whole_document_local_ref_integrity_on_real_artifact(self):
  doc=json.loads((ROOT/'src/presentation/assets/openapi.json').read_text())
  dangling=check_local_refs(doc)
  self.assertEqual(dangling,[],f"Found dangling local schema references in real artifact: {dangling}")
  schemas=doc['components']['schemas']
  self.assertIn('AnnotationsItemWrite',schemas)
  self.assertEqual(schemas['AnnotationsItemWrite']['required'],['expected_revision','item'])
  self.assertEqual(schemas['AnnotationsCreate']['required'],['schema_version','document'])
  self.assertEqual(schemas['AnnotationsRoomPatch']['required'],['expected_revision','operation'])
  self.assertEqual(schemas['AnnotationsItemPatch']['required'],['expected_revision','changes'])
  for name in ['AnnotationsCreate','AnnotationsItemWrite','AnnotationsItemPatch','AnnotationsRoomPatch']:
   self.assertFalse(schemas[name]['additionalProperties'])
  self.assertNotIn('AnnotationsEdit',schemas)
  self.assertEqual(doc['paths']['/apps/annotations/v1/instant/{code}/items']['post']['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/AnnotationsItemWrite')
  delete=doc['paths']['/apps/annotations/v1/instant/{code}/items/{id}']['delete']
  self.assertTrue(any(p.get('name')=='If-Match' and p.get('required') for p in delete['parameters']))
  self.assertIn('428',delete['responses'])

 def test_fixture_annotations_instant_items_contract(self):
  with tempfile.TemporaryDirectory(prefix='annotations-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for name in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/name,root/'src/core'/name)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   cert=root/'certifications_api/lib/presentation';cert.mkdir(parents=True)
   (cert/'mod.rs').write_text('pub fn router() { Router::new().route("/ready", get(ready)) }')
   repo=root/'annotations_api';(repo/'lib/presentation').mkdir(parents=True);(repo/'lib/domain').mkdir(parents=True)
   (repo/'lib/presentation/mod.rs').write_text('pub fn routes() { Router::new().route("/instant/{code}", get(read).put(create).patch(patch_room)).route("/instant/{code}/items", post(add_item)).route("/instant/{code}/items/{id}", delete(remove).put(replace).patch(patch_item)) }')
   (repo/'lib/domain/rooms.rs').write_text('''#[serde(deny_unknown_fields)]
pub struct Create {
 pub schema_version: i64,
 pub document: Value,
}
#[serde(deny_unknown_fields)]
pub struct ItemWrite {
 pub expected_revision: i64,
 pub item: Value,
}
#[serde(deny_unknown_fields)]
pub struct ItemPatch {
 pub expected_revision: i64,
 pub changes: Value,
}
#[serde(deny_unknown_fields)]
pub struct RoomPatch {
 pub expected_revision: i64,
 pub operation: Value,
}
''')
   res=subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],capture_output=True,text=True)
   self.assertEqual(res.returncode,0,res.stderr+res.stdout)
   doc=json.loads((root/'src/presentation/assets/openapi.json').read_text())
   schemas=doc['components']['schemas']
   self.assertIn('AnnotationsItemWrite',schemas)
   self.assertEqual(schemas['AnnotationsItemWrite']['required'],['expected_revision','item'])
   self.assertIn('expected_revision',schemas['AnnotationsItemWrite']['properties'])
   self.assertIn('item',schemas['AnnotationsItemWrite']['properties'])
   self.assertNotIn('kind',schemas['AnnotationsItemWrite']['properties'])
   self.assertNotIn('text',schemas['AnnotationsItemWrite']['properties'])
   self.assertNotIn('AnnotationsEdit',schemas)
   item_op=doc['paths']['/apps/annotations/v1/instant/{code}/items']['post']
   self.assertEqual(item_op['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/AnnotationsItemWrite')
   for method,model in [('put','AnnotationsCreate'),('patch','AnnotationsRoomPatch')]:
    op=doc['paths']['/apps/annotations/v1/instant/{code}'][method]
    self.assertEqual(op['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/'+model)
   for method,model in [('put','AnnotationsItemWrite'),('patch','AnnotationsItemPatch')]:
    op=doc['paths']['/apps/annotations/v1/instant/{code}/items/{id}'][method]
    self.assertEqual(op['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/'+model)
   for name,required in [('AnnotationsCreate',['schema_version','document']),('AnnotationsItemWrite',['expected_revision','item']),('AnnotationsRoomPatch',['expected_revision','operation']),('AnnotationsItemPatch',['expected_revision','changes'])]:
    self.assertEqual(schemas[name]['required'],required)
    self.assertFalse(schemas[name]['additionalProperties'])
   delete=doc['paths']['/apps/annotations/v1/instant/{code}/items/{id}']['delete']
   self.assertTrue(any(p.get('name')=='If-Match' and p.get('required') for p in delete['parameters']))
   self.assertIn('428',delete['responses'])
   self.assertIn('--header "If-Match: <etag>"',delete['x-codeSamples'][0]['source'])

 def test_fixture_local_ref_integrity(self):
  with tempfile.TemporaryDirectory(prefix='integrity-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for name in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/name,root/'src/core'/name)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   cert=root/'certifications_api/lib/presentation';cert.mkdir(parents=True)
   (cert/'mod.rs').write_text('pub fn router() { Router::new().route("/ready", get(ready)) }')
   res=subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],capture_output=True,text=True)
   self.assertEqual(res.returncode,0,res.stderr+res.stdout)
   doc=json.loads((root/'src/presentation/assets/openapi.json').read_text())
   dangling=check_local_refs(doc)
   self.assertEqual(dangling,[],f"Found dangling local schema references in fixture: {dangling}")

 def test_fixture_annotations_prepared_certifications_contract(self):
  with tempfile.TemporaryDirectory(prefix='annotations-prep-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for name in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/name,root/'src/core'/name)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   cert=root/'certifications_api/lib/presentation';cert.mkdir(parents=True)
   (cert/'mod.rs').write_text('pub fn router() { Router::new().route("/ready", get(ready)) }')
   repo=root/'annotations_api';(repo/'lib/presentation').mkdir(parents=True);(repo/'lib/domain').mkdir(parents=True)
   (repo/'lib/presentation/mod.rs').write_text('pub fn routes() { Router::new().route("/notes/{note_id}/certifications/prepared", post(create_prepared_certification)) }')
   (repo/'lib/domain/notes.rs').write_text('''pub struct PreparedCertificationSourceInput {
    pub kind: Option<String>,
    pub file_id: Option<String>,
    pub revision_id: Option<String>,
    pub selection_kind: Option<String>,
    pub selection_spec: Option<String>,
}
pub struct PreparedCertificationConfigInput {
    pub language: Option<String>,
    pub count: Option<i64>,
}
pub struct PreparedCertificationInput {
    pub title: String,
    pub description: Option<String>,
    pub expected_revision: Option<i64>,
    pub sources: Vec<PreparedCertificationSourceInput>,
    pub config: Option<PreparedCertificationConfigInput>,
}
''')
   res=subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],capture_output=True,text=True)
   self.assertEqual(res.returncode,0,res.stderr+res.stdout)
   doc=json.loads((root/'src/presentation/assets/openapi.json').read_text())
   schemas=doc['components']['schemas']
   self.assertIn('AnnotationsPreparedCertificationInput',schemas)
   self.assertIn('AnnotationsPreparedCertificationSourceInput',schemas)
   self.assertIn('AnnotationsPreparedCertificationConfigInput',schemas)
   self.assertEqual(schemas['AnnotationsPreparedCertificationInput']['required'],['title','sources'])
   prep_op=doc['paths']['/apps/annotations/v1/notes/{note_id}/certifications/prepared']['post']
   self.assertEqual(prep_op['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/AnnotationsPreparedCertificationInput')
   self.assertEqual(prep_op['responses']['201']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_StudyDetail')

 def test_committed_artifact_annotations_prepared_certification_contract(self):
  doc=json.loads((ROOT/'src/presentation/assets/openapi.json').read_text())
  paths=doc.get('paths',{})
  prep_path='/apps/annotations/v1/notes/{note_id}/certifications/prepared'
  self.assertIn(prep_path,paths)
  prep_op=paths[prep_path]['post']
  self.assertEqual(prep_op['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/AnnotationsPreparedCertificationInput')
  self.assertEqual(prep_op['responses']['201']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_StudyDetail')
  schemas=doc.get('components',{}).get('schemas',{})
  self.assertIn('AnnotationsPreparedCertificationInput',schemas)
  self.assertIn('AnnotationsPreparedCertificationSourceInput',schemas)
  self.assertIn('AnnotationsPreparedCertificationConfigInput',schemas)
  self.assertEqual(schemas['AnnotationsPreparedCertificationInput']['required'],['title','sources'])
  self.assertEqual(prep_op.get('x-source-tree-sha256'),'7170f813dc07bf42510b6045c61f6523f777d2319b6fd7cec3c04cb015b095c9')
  self.assertEqual(check_local_refs(doc),[])

 def test_committed_artifact_certifications_visual_routes_contract(self):
  doc=json.loads((ROOT/'src/presentation/assets/openapi.json').read_text())
  paths=doc.get('paths',{})

  # 1. visual_jobs
  vj_path='/apps/certifications/v1/studies/{study_id}/questions/{question_id}/visual_jobs'
  self.assertIn(vj_path,paths)
  vj_op=paths[vj_path]['post']
  self.assertEqual(vj_op['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_PrepareVisualJobInput')
  self.assertEqual(vj_op['responses']['201']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_PreparedVisualJobResult')
  for code in ['201','401','403','404','409','410','422','503']:
   self.assertIn(code,vj_op['responses'])

  # 2. visuals
  vs_path='/apps/certifications/v1/studies/{study_id}/questions/{question_id}/visuals'
  self.assertIn(vs_path,paths)
  vs_op=paths[vs_path]['post']
  self.assertEqual(vs_op['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_UploadVisualInput')
  self.assertEqual(vs_op['responses']['201']['content']['application/json']['schema']['$ref'],'#/components/schemas/Certifications_UploadVisualReceipt')
  for code in ['201','400','401','403','404','409','410','422','503']:
   self.assertIn(code,vs_op['responses'])

  # 3. visuals/{visual_id}
  vg_path='/apps/certifications/v1/studies/{study_id}/questions/{question_id}/visuals/{visual_id}'
  self.assertIn(vg_path,paths)
  vg_op=paths[vg_path]['get']
  self.assertIn('image/png',vg_op['responses']['200']['content'])
  self.assertEqual(vg_op['responses']['200']['headers']['Cache-Control']['schema']['example'],'no-store')
  self.assertIn('no-store',vg_op['responses']['200']['description'])
  for code in ['200','403','404','503']:
   self.assertIn(code,vg_op['responses'])

  # 3b. pinned attempt visual
  att_path='/apps/certifications/v1/attempts/{attempt_id}/question_versions/{question_version_id}/visuals/{visual_id}'
  self.assertIn(att_path,paths)
  att_op=paths[att_path]['get']
  self.assertIn('image/png',att_op['responses']['200']['content'])
  self.assertEqual(att_op['responses']['200']['headers']['Cache-Control']['schema']['example'],'private, no-store')
  self.assertEqual(att_op['responses']['200']['headers']['X-Content-Type-Options']['schema']['example'],'nosniff')
  for code in ['200','401','403','404','503']:
   self.assertIn(code,att_op['responses'])
  self.assertTrue(att_op['x-source'].startswith('certifications_api/lib/presentation/attempts.rs:'))
  self.assertEqual(att_op['x-source-tree-sha256'],'9099bab4e9f99aa3a415423b20ef517c2c5b713dcee9575872711209119cf31c')

  # 4. legacy visual
  vl_path='/apps/certifications/v1/studies/{study_id}/questions/{question_id}/visual'
  self.assertIn(vl_path,paths)
  vl_op=paths[vl_path]['post']
  self.assertTrue(vl_op.get('deprecated'))
  self.assertNotIn('requestBody',vl_op)
  for code in ['403','404','409','422']:
   self.assertIn(code,vl_op['responses'])
  self.assertIn('deprecated_visual_endpoint',vl_op['responses']['422']['description'])

  # 5. DTO schemas and properties
  schemas=doc.get('components',{}).get('schemas',{})
  for s in ['Certifications_PrepareVisualJobInput','Certifications_PreparedVisualJobResult','Certifications_RenderJobDescriptor','Certifications_UploadVisualInput','Certifications_QuestionVisual','Certifications_UploadVisualReceipt','Certifications_AttemptVisualReference']:
   self.assertIn(s,schemas)

  self.assertEqual(schemas['Certifications_PrepareVisualJobInput']['required'],['template_id','template_version','mapping','config','source'])
  self.assertEqual(schemas['Certifications_UploadVisualInput']['required'],['question_version_id','render_job_id','png_base64'])
  self.assertEqual(schemas['Certifications_RenderJobDescriptor']['required'],['job_id','template_id','template_version','mapping','config','rows','width','height','scale','expires_at','fields'])
  self.assertEqual(schemas['Certifications_QuestionVisual']['required'],['id','mime_type','created_at'])
  self.assertNotIn('fsm_ref',schemas['Certifications_QuestionVisual']['properties'])
  self.assertNotIn('fsm_ref',schemas['Certifications_QuestionVisual'].get('required',[]))
  self.assertEqual(schemas['Certifications_UploadVisualReceipt']['required'],['id','mime_type','created_at','prepared_question_version_id','result_question_version_id','result_quiz_version_id'])
  self.assertEqual(schemas['Certifications_AttemptVisualReference']['required'],['id','mime_type','created_at'])
  self.assertEqual(schemas['Certifications_TakingQuestion']['properties']['visuals']['items']['$ref'],'#/components/schemas/Certifications_AttemptVisualReference')
  self.assertIn('visuals',schemas['Certifications_TakingQuestion']['required'])
  self.assertEqual(schemas['Certifications_ReviewedQuestion']['properties']['visuals']['items']['$ref'],'#/components/schemas/Certifications_AttemptVisualReference')
  self.assertIn('visuals',schemas['Certifications_ReviewedQuestion']['required'])
  self.assertEqual(check_local_refs(doc),[])

 def test_serde_skip_parser(self):
  with tempfile.TemporaryDirectory() as tmp:
   tpath=pathlib.Path(tmp)
   (tpath/'test.rs').write_text('''
pub struct ParserRegressionTarget {
    pub normal_field: String,
    #[serde(skip)]
    pub private_skip: String,
    #[serde(skip_serializing)]
    pub private_fsm_ref: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_config: Option<i64>,
}
''')
   import importlib.util
   spec=importlib.util.spec_from_file_location("generate_docs",ROOT/'scripts/generate_docs.py')
   gd=importlib.util.module_from_spec(spec)
   with tempfile.TemporaryDirectory(prefix='docs-parser-workspace-') as workspace:
    with patch.object(sys,'argv',[str(ROOT/'scripts/generate_docs.py'),'--workspace',workspace,'--check']):
     try:
      spec.loader.exec_module(gd)
     except SystemExit as exc:
      # Importing the generator executes its CLI. A deliberately empty, owned
      # workspace cannot reproduce the checked-in full cohort, but it still
      # defines the parser functions before the expected --check mismatch.
      self.assertIn('Central contracts differ from source',str(exc))
   gd.rust_models(tpath,source=".")
   target=gd.components.get('ParserRegressionTarget')
   self.assertIsNotNone(target)
   props=target['properties']
   req=target.get('required',[])
   self.assertIn('normal_field',props)
   self.assertIn('normal_field',req)
   self.assertNotIn('private_skip',props)
   self.assertNotIn('private_fsm_ref',props)
   self.assertIn('config',props)
   self.assertNotIn('config',req)
   self.assertIn('default_config',props)
   self.assertNotIn('default_config',req)

 def test_accepted_v2_routes_retained(self):
  doc_path=ROOT/'src/presentation/assets/openapi.json'
  self.assertTrue(doc_path.exists())
  doc=json.loads(doc_path.read_text())
  paths=doc.get('paths',{})
  self.assertGreaterEqual(len(paths),319)
  ops_count=sum(len(m) for m in paths.values())
  self.assertGreaterEqual(ops_count,432)
  # Notes accepted V2 routes
  self.assertIn('/apps/annotations/v1/content_jobs',paths)
  self.assertIn('/apps/annotations/v1/content_jobs/{job_id}',paths)
  self.assertIn('/apps/annotations/v1/content_jobs/{job_id}/events',paths)
  self.assertIn('/apps/annotations/v1/content_jobs/{job_id}/execution',paths)
  self.assertIn('/apps/annotations/v1/notes/{note_id}/reports',paths)
  self.assertIn('/apps/annotations/v1/tasks',paths)
  # Cortex remote sessions accepted V2 routes
  self.assertIn('/apps/cortex/v1/remote/sessions',paths)
  self.assertIn('/apps/cortex/v1/remote/sessions/{id}',paths)
  self.assertIn('/apps/cortex/v1/remote/sessions/{id}/approvals/{approval_id}',paths)
  self.assertIn('/apps/cortex/v1/remote/sessions/{id}/cancel',paths)
  self.assertIn('/apps/cortex/v1/remote/sessions/{session_id}/children',paths)
  # Reports accepted V2 routes
  self.assertIn('/apps/reports/v1/items/{id}',paths)
  self.assertIn('/apps/reports/v1/templates',paths)
  self.assertIn('/apps/reports/v1/render_jobs',paths)
  # Certifications accepted V2 visual route and source tree hash
  cert_att_path='/apps/certifications/v1/attempts/{attempt_id}/question_versions/{question_version_id}/visuals/{visual_id}'
  self.assertIn(cert_att_path,paths)
  cert_att_op=paths[cert_att_path]['get']
  self.assertEqual(cert_att_op.get('x-source-tree-sha256'),'9099bab4e9f99aa3a415423b20ef517c2c5b713dcee9575872711209119cf31c')
  self.assertTrue(cert_att_op.get('x-source','').startswith('certifications_api/lib/presentation/attempts.rs'))

 def test_reports_visual_binding_contract(self):
  doc=json.loads((ROOT/'src/presentation/assets/openapi.json').read_text())
  paths=doc.get('paths',{})
  schemas=doc.get('components',{}).get('schemas',{})

  templates=paths['/apps/reports/v1/projects/{project}/templates']['get']
  self.assertEqual(templates.get('x-access-level'),'public')
  self.assertTrue(templates.get('x-source','').endswith('reports/engine/src/presentation/api/server.rs:240'))
  self.assertEqual(templates.get('x-source-tree-sha256'),'aa0b8bbf1288601cf1957344ec2385db49af78498a60351e0be7ab575c50341b')
  template_response=templates['responses']['200']['content']['application/json']['schema']
  self.assertEqual(template_response['properties']['templates']['items']['$ref'],'#/components/schemas/TemplateDiscoveryItem')
  self.assertIn('Cache-Control',templates['responses']['200']['headers'])

  global_templates=paths['/apps/reports/v1/templates']['get']
  self.assertEqual(global_templates['responses']['200']['content']['application/json']['schema']['properties']['templates']['type'],'array')
  overrides=json.loads((ROOT/'src/presentation/assets/descriptions.json').read_text())
  self.assertNotIn('404',overrides['GET /apps/reports/v1/templates']['responses'])

  visual_path='/apps/reports/v1/projects/{project}/admin/reports/{report}/datasets/{dataset}/visual'
  visual=paths[visual_path]['put']
  self.assertEqual(visual.get('x-access-level'),'administrator')
  self.assertTrue(visual.get('x-source','').endswith('reports/engine/src/presentation/api/server.rs:186'))
  self.assertEqual(visual.get('x-source-tree-sha256'),'aa0b8bbf1288601cf1957344ec2385db49af78498a60351e0be7ab575c50341b')
  self.assertEqual(visual['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/CardVisualBinding')
  self.assertEqual(visual['responses']['200']['content']['application/json']['schema']['$ref'],'#/components/schemas/CardVisualBinding')
  self.assertIn('Cache-Control',visual['responses']['200']['headers'])
  self.assertEqual(visual['summary'],'Set the visual binding for a report dataset')
  self.assertIn('400',visual['responses'])
  self.assertIn('401',visual['responses'])
  self.assertIn('403',visual['responses'])
  self.assertIn('404',visual['responses'])
  self.assertIn('409',visual['responses'])
  self.assertIn('422',visual['responses'])
  self.assertIn('503',visual['responses'])
  binding=schemas['CardVisualBinding']['properties']
  self.assertEqual(binding['template']['type'],'string')
  self.assertEqual(binding['version']['type'],'integer')
  self.assertEqual(binding['mapping']['type'],'object')
  self.assertEqual(binding['options']['type'],'object')

  card_order=schemas['ReportMetadata']['properties']['card_order']
  self.assertEqual(card_order['type'],'array')
  self.assertIn('then the others by ID',card_order['description'])

  self.assertIn('Discover published visual-template versions',overrides['GET /apps/reports/v1/projects/{project}/templates']['description'])
  self.assertIn('exact published version',overrides['PUT '+visual_path]['description'])
  self.assertIn('card_order',overrides['GET /apps/reports/v1/projects/{project}/reports/{report}']['description'])
  self.assertIn('card_order',overrides['GET /apps/reports/v1/projects/{project}/showcase/{report}']['description'])

 def test_auth_apps_handoff_contract(self):
  doc=json.loads((ROOT/'src/presentation/assets/openapi.json').read_text())
  schemas=doc.get('components',{}).get('schemas',{})
  auth=schemas['AuthRequestModel']['properties']
  self.assertTrue({'handoff_id','challenge','platform'}.issubset(auth))
  oauth=schemas['OAuthStartRequestModel']['properties']
  self.assertTrue({'handoff_id','challenge','platform'}.issubset(oauth))

  login=doc['paths']['/user/sync/v1/log-in']['patch']
  self.assertEqual(login.get('x-access-level'),'public')
  self.assertEqual(set(login['responses']),{'200','400','401','403','409','410','422','429','503'})
  signup=doc['paths']['/user/sync/v1/sign-up']['post']
  self.assertEqual(set(signup['responses']),{'201','400','403','409','410','422','429','503'})
  oauth_start=doc['paths']['/user/sync/v1/oauth/start']['post']
  self.assertEqual(set(oauth_start['responses']),{'200','400','403','422','503'})
  oauth_callback=doc['paths']['/user/sync/v1/oauth/callback']['post']
  self.assertEqual(set(oauth_callback['responses']),{'200','400','403','409','410','422'})
  for path in ['/user/sync/v1/password-recovery','/user/sync/v1/email-confirmation-resend']:
   self.assertEqual(set(doc['paths'][path]['post']['responses']),{'200','400','422','429'})
  self.assertEqual(set(doc['paths']['/user/sync/v1/reset-password']['post']['responses']),{'200','400','422'})
  logout=doc['paths']['/user/sync/v1/log-out']['post']
  self.assertEqual(set(logout['responses']),{'200','403'})
  self.assertTrue(any(p.get('name')=='X-CSRF-Token' and p.get('in')=='header' for p in logout.get('parameters',[])))
  profile=doc['paths']['/user/info/v1/']
  self.assertEqual(set(profile['get']['responses']),{'200','400','403'})
  self.assertEqual(set(profile['patch']['responses']),{'200','403','500'})
  self.assertTrue(any(p.get('name')=='X-CSRF-Token' and p.get('in')=='header' for p in profile['patch'].get('parameters',[])))
  self.assertEqual(set(doc['paths']['/user/info/v1/all']['get']['responses']),{'200','400','403'})
  self.assertEqual(doc['paths']['/user/info/v1/all']['get'].get('x-access-level'),'administrator')
  exchange=doc['paths']['/apps/api/v1/exchange']
  preview=exchange['get']
  self.assertTrue(any(p.get('name')=='handoff_id' and p.get('in')=='query' and p.get('required') for p in preview['parameters']))
  self.assertTrue(any(p.get('name')=='Origin' and p.get('in')=='header' and p.get('required') for p in preview['parameters']))
  self.assertIn('503',preview['responses'])
  finish=exchange['post']
  self.assertEqual(set(finish['responses']),{'200','400','401','403','409','410','429','503'})

 def test_consumer_and_cortex_contract_corrections(self):
  doc=json.loads((ROOT/'src/presentation/assets/openapi.json').read_text())
  paths=doc.get('paths',{})
  schemas=doc.get('components',{}).get('schemas',{})

  # 1. Cortex 12 concrete operations and 2 graph operations
  cr_post=paths['/apps/cortex/v1/remote/sessions/{session_id}/children']['post']
  self.assertEqual(cr_post['responses']['201']['content']['application/json']['schema']['properties']['data']['$ref'],'#/components/schemas/Cortex_src_domain_services_agent_runs_ChildRun')
  self.assertNotIn('x-discovery-gaps',cr_post)

  cr_get=paths['/apps/cortex/v1/remote/sessions/{session_id}/children/{child_id}']['get']
  self.assertEqual(cr_get['responses']['200']['content']['application/json']['schema']['properties']['data']['$ref'],'#/components/schemas/Cortex_src_domain_services_agent_runs_ChildRun')

  cr_events=paths['/apps/cortex/v1/remote/sessions/{session_id}/children/{child_id}/events']['post']
  self.assertEqual(cr_events['responses']['200']['content']['application/json']['schema']['properties']['data']['$ref'],'#/components/schemas/Cortex_src_domain_services_agent_runs_ChildRunEvent')

  cr_cancel=paths['/apps/cortex/v1/remote/sessions/{session_id}/children/{child_id}/cancel']['post']
  self.assertEqual(cr_cancel['responses']['202']['content']['application/json']['schema']['properties']['data']['$ref'],'#/components/schemas/Cortex_src_domain_services_agent_runs_ChildRunEvent')

  cr_act=paths['/apps/cortex/v1/remote/sessions/{session_id}/children/{child_id}/actions']['post']
  self.assertEqual(cr_act['responses']['201']['content']['application/json']['schema']['properties']['data']['$ref'],'#/components/schemas/Cortex_src_domain_services_agent_runs_ChildRunEvent')

  cr_ans=paths['/apps/cortex/v1/remote/sessions/{session_id}/children/{child_id}/actions/{action_id}/answer']['post']
  self.assertEqual(cr_ans['responses']['200']['content']['application/json']['schema']['properties']['data']['$ref'],'#/components/schemas/Cortex_src_domain_services_agent_runs_ChildRunEvent')

  b_child=paths['/apps/cortex/v1/remote/sessions/{remote_session_id}/outputs/{chat_session_id}/{output_id}/children']['post']
  self.assertIn('201',b_child['responses'])
  self.assertIn('200',b_child['responses'])
  self.assertEqual(b_child['responses']['201']['content']['application/json']['schema']['properties']['data']['$ref'],'#/components/schemas/Cortex_src_presentation_agent_runs_BoundChildView')

  b_act=paths['/apps/cortex/v1/remote/sessions/{remote_session_id}/outputs/{chat_session_id}/{output_id}/actions']['post']
  self.assertEqual(b_act['responses']['201']['content']['application/json']['schema']['properties']['data']['$ref'],'#/components/schemas/Cortex_src_presentation_agent_runs_OutputActionView')

  tool_res=paths['/apps/cortex/v1/chats/{session_id}/outputs/{output_id}/tool-results']['post']
  self.assertIn('202',tool_res['responses'])
  result_body=tool_res['requestBody']['content']['application/json']['schema']
  self.assertFalse(result_body['additionalProperties'])
  self.assertEqual(result_body['properties']['result']['oneOf'][0]['properties']['output']['x-max-utf8-bytes'],32768)
  self.assertEqual(result_body['required'],['call_id','name','result'])
  self.assertEqual([variant['required'] for variant in result_body['properties']['result']['oneOf']],[['output'],['context_required']])
  context_body=result_body['properties']['result']['oneOf'][1]['properties']['context_required']
  self.assertFalse(context_body['additionalProperties'])
  self.assertEqual(context_body['required'],['workspace_context_file_id','action_digest'])
  result_data=tool_res['responses']['202']['content']['application/json']['schema']['properties']['data']
  self.assertEqual(len(result_data['oneOf']),2)
  self.assertEqual(result_data['oneOf'][0]['required'],['session_id','output_id','call_id'])
  self.assertEqual(result_data['oneOf'][1]['required'],['protocol_version','session_id','output_id','call_id','name','disposition','action_digest','context_digest'])
  self.assertEqual(tool_res.get('x-discovery-gaps',[]),[])

  heartbeat=paths['/apps/cortex/v1/remote/sessions/{id}/heartbeat']['post']
  self.assertIn('200',heartbeat['responses'])
  self.assertNotIn('201',heartbeat['responses'])
  heartbeat_data=heartbeat['responses']['200']['content']['application/json']['schema']['properties']['data']
  self.assertEqual(heartbeat_data['$ref'],'#/components/schemas/Cortex_src_domain_services_remote_cli_RemoteCliHeartbeatView')
  self.assertEqual(schemas['Cortex_src_domain_services_remote_cli_RemoteCliHeartbeatView']['required'],['session_id','last_seen_ms','expires_at_ms'])

  tool_progress=paths['/apps/cortex/v1/chats/{session_id}/outputs/{output_id}/tool-progress']['post']
  progress_body_ref=tool_progress['requestBody']['content']['application/json']['schema']['$ref'].rsplit('/',1)[-1]
  self.assertEqual(schemas[progress_body_ref]['required'],['call_id','name'])
  progress_data=tool_progress['responses']['200']['content']['application/json']['schema']['properties']['data']
  self.assertEqual(progress_data['properties']['state']['enum'],['awaiting_approval','running'])
  self.assertEqual(progress_data['properties']['remaining_ms']['minimum'],1)
  self.assertEqual(tool_progress.get('x-discovery-gaps',[]),[])

  mg=paths['/apps/cortex/v1/memory-graph']['get']
  self.assertIn('x-discovery-gaps',mg)
  self.assertEqual(mg['x-discovery-gaps'],['Upstream memory graph node and edge metadata fields vary by memory type and are passed through.'])

  # 2. Reports consumer schemas & integer scale
  embed_op=paths['/apps/reports/v1/projects/{project}/reports/{report}/cards/{dataset}/embed']['get']
  self.assertEqual(embed_op['responses']['200']['content']['application/json']['schema']['$ref'],'#/components/schemas/ViewerEmbedDescriptor')

  rj_post=paths['/apps/reports/v1/render_jobs']['post']
  self.assertEqual(rj_post['responses']['201']['content']['application/json']['schema']['$ref'],'#/components/schemas/RenderJob')

  scale_prop=schemas['CreateRenderJobInput']['properties']['scale']
  self.assertEqual(scale_prop['anyOf'],[{'type':'integer'},{'type':'null'}])

  # 3. Notes mutation contracts
  notes_post=paths['/apps/annotations/v1/notes']['post']
  self.assertIn('201',notes_post['responses'])
  self.assertIn('200',notes_post['responses'])
  self.assertIn('ETag',notes_post['responses']['201']['headers'])

  note_put=paths['/apps/annotations/v1/notes/{note_id}']['put']
  self.assertTrue(any(p.get('name')=='If-Match' and p.get('in')=='header' for p in note_put.get('parameters',[])))
  self.assertIn('ETag',note_put['responses']['200']['headers'])

  note_del=paths['/apps/annotations/v1/notes/{note_id}']['delete']
  self.assertTrue(any(p.get('name')=='If-Match' and p.get('in')=='header' for p in note_del.get('parameters',[])))
  self.assertIn('204',note_del['responses'])
  self.assertEqual(note_del['responses']['200']['content']['application/json']['schema']['$ref'],'#/components/schemas/AnnotationsDeleteNoteOutcome')

  ref_post=paths['/apps/annotations/v1/notes/{note_id}/reports']['post']
  self.assertIn('201',ref_post['responses'])
  self.assertEqual(ref_post['requestBody']['content']['application/json']['schema']['$ref'],'#/components/schemas/AnnotationsRegisterReportReferenceInput')

  # 4. README pinned accepted source
  readme=(ROOT/'README.md').read_text()
  self.assertIn('78e6f489edeed7508c5be5b0889abf79c9d1a17e',readme)
  self.assertNotIn('accepted source `bb6b70e5`',readme)

 def test_code_samples_and_error_status_contracts(self):
  doc=json.loads((ROOT/'src/presentation/assets/openapi.json').read_text())
  paths=doc.get('paths',{})

  note_put=paths['/apps/annotations/v1/notes/{note_id}']['put']
  put_sample=note_put['x-codeSamples'][0]['source']
  self.assertIn('--cookie "sid=<session>; csrf=<csrf>"',put_sample)
  self.assertIn('--header "X-CSRF-Token: <csrf>"',put_sample)
  self.assertIn('--header "If-Match: <etag>"',put_sample)
  self.assertIn('428',note_put['responses'])
  self.assertIn('409',note_put['responses'])
  self.assertIn('422',note_put['responses'])
  self.assertNotIn('412',note_put['responses'])

  note_del=paths['/apps/annotations/v1/notes/{note_id}']['delete']
  del_sample=note_del['x-codeSamples'][0]['source']
  self.assertIn('--header "X-CSRF-Token: <csrf>"',del_sample)
  self.assertIn('--header "If-Match: <etag>"',del_sample)
  self.assertIn('428',note_del['responses'])
  self.assertIn('409',note_del['responses'])
  self.assertIn('422',note_del['responses'])
  self.assertNotIn('412',note_del['responses'])

  pub_put=paths['/apps/annotations/v1/notes/{note_id}/publication']['put']
  self.assertIn('428',pub_put['responses'])
  self.assertIn('409',pub_put['responses'])
  self.assertIn('422',pub_put['responses'])
  self.assertNotIn('412',pub_put['responses'])

  pub_del=paths['/apps/annotations/v1/notes/{note_id}/publication']['delete']
  self.assertIn('428',pub_del['responses'])
  self.assertIn('409',pub_del['responses'])
  self.assertIn('422',pub_del['responses'])
  self.assertNotIn('412',pub_del['responses'])

  cr_post=paths['/apps/cortex/v1/remote/sessions/{session_id}/children']['post']
  self.assertIn('404',cr_post['responses'])
  self.assertIn('409',cr_post['responses'])
  self.assertIn('403',cr_post['responses'])

  cr_events=paths['/apps/cortex/v1/remote/sessions/{session_id}/children/{child_id}/events']['post']
  self.assertIn('403',cr_events['responses'])

  cr_events_get=paths['/apps/cortex/v1/remote/sessions/{session_id}/children/{child_id}/events']['get']
  self.assertIn('404',cr_events_get['responses'])

  cr_cancel=paths['/apps/cortex/v1/remote/sessions/{session_id}/children/{child_id}/cancel']['post']
  self.assertIn('403',cr_cancel['responses'])

  cr_out_act=paths['/apps/cortex/v1/remote/sessions/{remote_session_id}/outputs/{chat_session_id}/{output_id}/actions']['post']
  self.assertIn('403',cr_out_act['responses'])

  # Curated gateway cookie mutations must include X-CSRF-Token in samples
  for p in ['/apps/support/v1/attachments', '/apps/support/v1/tickets/{ticket_id}/read', '/apps/support/v1/tickets/{ticket_id}/messages/{message_id}/read']:
   m = 'post' if p.endswith('attachments') else 'patch'
   sample = paths[p][m]['x-codeSamples'][0]['source']
   self.assertIn('--header "X-CSRF-Token: <csrf>"', sample)

class CortexVoiceAndRemoteCliContractTests(unittest.TestCase):
 def test_chat_origin_history_partition_contract(self):
  doc=json.loads((ROOT/'src/presentation/assets/openapi.json').read_text())
  paths=doc['paths'];schemas=doc['components']['schemas']
  origin='Cortex_src_domain_models_storage_ChatOrigin'
  self.assertEqual(schemas[origin]['enum'],['web','cli'])
  self.assertEqual(schemas[origin]['default'],'web')
  create=paths['/apps/cortex/v1/chats']['post']
  new_chat_ref=create['requestBody']['content']['application/json']['schema']['$ref'].rsplit('/',1)[-1]
  new_chat=schemas[new_chat_ref]
  self.assertEqual(new_chat['properties']['chat_origin']['$ref'],'#/components/schemas/'+origin)
  self.assertNotIn('chat_origin',new_chat.get('required',[]))
  self.assertIn('defaults to `web`',create['description'])
  self.assertIn('authenticated owner',create['description'])
  self.assertEqual(schemas['Cortex_src_domain_models_storage_Chat']['properties']['chat_origin']['$ref'],'#/components/schemas/'+origin)
  list_op=paths['/apps/cortex/v1/chats']['get']
  list_origin=next(p for p in list_op['parameters'] if p['name']=='chat_origin')
  self.assertEqual(list_origin['schema']['$ref'],'#/components/schemas/'+origin);self.assertFalse(list_origin['required'])
  page=paths['/apps/cortex/v1/chats/{session_id}']['get']
  self.assertIn('a missing chat or mismatched history partition is reported as not found',page['description'])
  page_origin=next(p for p in page['parameters'] if p['name']=='chat_origin')
  self.assertEqual(page_origin['schema']['$ref'],'#/components/schemas/'+origin);self.assertFalse(page_origin['required'])
  next_input=paths['/apps/cortex/v1/chats/{session_id}/inputs']['post']
  next_origin=next(p for p in next_input['parameters'] if p['name']=='chat_origin')
  self.assertEqual(next_origin['schema']['$ref'],'#/components/schemas/'+origin);self.assertFalse(next_origin['required'])
  body_ref=next_input['requestBody']['content']['application/json']['schema']['$ref'].rsplit('/',1)[-1]
  self.assertNotIn('chat_origin',schemas[body_ref]['properties'])
  for path,methods in paths.items():
   if path.startswith('/apps/cortex/v1/chats/{session_id}/outputs/') or path.startswith('/apps/cortex/v1/remote/sessions/'):
    for op in methods.values():
     self.assertNotIn('chat_origin',[p['name'] for p in op.get('parameters',[])],path)
  child=paths['/apps/cortex/v1/remote/sessions/{session_id}/children']['post']
  child_ref=child['requestBody']['content']['application/json']['schema']['$ref'].rsplit('/',1)[-1]
  self.assertNotIn('chat_origin',schemas[child_ref]['properties'])
  self.assertIn('automatically classified in CLI history',child['description'])

 def _matches_reserved_clause(self, clause, payload):
  if clause.get('type') == 'object' and not isinstance(payload,dict):return False
  if not set(clause.get('required',[])).issubset(payload if isinstance(payload,dict) else {}):return False
  for key,expected in clause.get('properties',{}).items():
   if key in payload and 'const' in expected and payload[key]!=expected['const']:return False
  return True

 def test_transient_voice_and_typed_cli_progress_contracts(self):
  with tempfile.TemporaryDirectory(prefix='cortex-voice-doc-test-') as tmp:
   root=pathlib.Path(tmp);(root/'scripts').mkdir();(root/'src/core').mkdir(parents=True);(root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py');shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for name in ('defaults.json','apps.json'):shutil.copy(ROOT/'src/core'/name,root/'src/core'/name)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   shutil.copy(ROOT/'src/presentation/assets/descriptions.json',root/'src/presentation/assets/descriptions.json')
   cortex=root/'cortex_api';(cortex/'src/presentation').mkdir(parents=True);(cortex/'src/domain/services').mkdir(parents=True)
   (cortex/'src/presentation/mod.rs').write_text('''pub fn app_router() { files::router(); remote_cli::routes(); }\n''')
   (cortex/'src/presentation/files.rs').write_text('''
pub fn router() -> Router {
 Router::new().route("/voice/transcriptions", post(transcribe)).route("/files", post(upload))
}
async fn transcribe(form: Multipart) {}
async fn upload(form: Multipart) {}
''')
   (cortex/'src/presentation/remote_cli.rs').write_text('''
pub fn routes() -> Router {
 Router::new().route("/remote/sessions/{id}/events", post(post_cli_event).get(ctrl_events_sse))
}
async fn post_cli_event(Json(req): Json<PostCliEventReq>) {}
async fn ctrl_events_sse() {}
#[derive(Deserialize, Serialize)]
pub struct PostCliEventReq {
 pub kind: RemoteEventKind,
 pub payload: serde_json::Value,
 pub ack_command_id: Option<u64>,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
 pub enum RemoteEventKind { Prompt, Progress, AnswerPart }
''')
   (cortex/'src/domain/services/remote_cli.rs').write_text('''
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteCliEvent {
 pub id: u64,
 pub kind: RemoteEventKind,
 pub payload: serde_json::Value,
 pub created_at_ms: u64,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CliCommandCatalog {
 pub version: u8,
 pub commands: Vec<CliCommandDescriptor>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CliCommandDescriptor {
 pub name: String,
 pub description: String,
 pub remote_safe: bool,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CliCommandResult {
 pub version: u8,
 pub text: String,
}
''')
   result=subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root)],capture_output=True,text=True)
   self.assertEqual(result.returncode,0,result.stderr)
   spec=json.loads((root/'src/presentation/assets/openapi.json').read_text());paths=spec['paths'];schemas=spec['components']['schemas']
   voice=paths['/apps/cortex/v1/voice/transcriptions']['post']
   voice_fields=voice['requestBody']['content']['multipart/form-data']['schema']
   self.assertEqual(set(voice_fields['properties']),{'file','app_id'})
   self.assertEqual(voice_fields['required'],['file','app_id'])
   self.assertFalse(voice_fields['additionalProperties'])
   self.assertEqual(set(voice['responses']),{'200','400','403','413','415','422','503'})
   self.assertIn('1063',voice['responses']['422']['description'])
   self.assertIn('temporary',paths['/apps/cortex/v1/files']['post']['requestBody']['content']['multipart/form-data']['schema']['properties'])
   post=paths['/apps/cortex/v1/remote/sessions/{id}/events']['post']
   post_schema=schemas['Cortex_src_presentation_remote_cli_PostCliEventReq']
   post_contract=post_schema['allOf'][-1]
   self.assertEqual(post_contract['if']['properties']['kind']['const'],'progress')
   self.assertEqual(post_schema['properties']['payload'],{})
   post_payload=post_contract['then']['properties']['payload']['oneOf']
   self.assertEqual(post['x-discovery-gaps'],[])
   self.assertEqual(post_payload[0]['properties']['stage']['const'],'cli_commands_v1')
   self.assertEqual(post_payload[1]['properties']['stage']['const'],'cli_command_result_v1')
   self.assertEqual(post_payload[1]['properties']['status']['enum'],['completed','failed','unsupported'])
   for branch in post_payload[:2]:
    self.assertEqual(branch['properties']['turn_id']['anyOf'],[{'type':'string'},{'type':'null'}])
    self.assertNotIn('turn_id',branch['required'])
    self.assertFalse(branch['additionalProperties'])
   progress_other=post_payload[2]
   self.assertNotIn('type',progress_other)
   self.assertIn({'type':'object','required':['command_catalog']},progress_other['not']['anyOf'])
   self.assertIn({'type':'object','required':['command_result']},progress_other['not']['anyOf'])
   self.assertIn({'type':'object','required':['stage'],'properties':{'stage':{'const':'cli_commands_v1'}}},progress_other['not']['anyOf'])
   reserved_filters=progress_other['not']['anyOf']
   for invalid in (
    {'stage':'cli_commands_v1'},
    {'stage':'cli_command_result_v1'},
    {'command_catalog':{}},
    {'command_result':{}},
   ):
    self.assertTrue(any(self._matches_reserved_clause(rule,invalid) for rule in reserved_filters),invalid)
   for ordinary in ('plain text',17,['legacy','payload'],{'existing':'open payload'}):
    self.assertFalse(any(self._matches_reserved_clause(rule,ordinary) for rule in reserved_filters),ordinary)
   non_progress=post_contract['else']['properties']['payload']['not']['anyOf']
   self.assertIn({'type':'object','required':['command_catalog']},non_progress)
   self.assertIn({'type':'object','required':['command_result']},non_progress)
   self.assertIn({'type':'object','required':['stage'],'properties':{'stage':{'const':'cli_command_result_v1'}}},non_progress)
   for wrong_kind_payload in (
    {'stage':'cli_commands_v1'},
    {'stage':'cli_command_result_v1'},
    {'command_catalog':{}},
    {'command_result':{}},
   ):
    self.assertTrue(any(self._matches_reserved_clause(rule,wrong_kind_payload) for rule in non_progress))
   catalog=schemas['Cortex_src_domain_services_remote_cli_CliCommandCatalog']
   self.assertEqual(catalog['properties']['commands']['maxItems'],16)
   self.assertEqual(catalog['x-maxSerializedBytes'],8192)
   command=schemas['Cortex_src_domain_services_remote_cli_CliCommandDescriptor']['properties']
   self.assertEqual(command['name']['pattern'],'^/[a-z][a-z0-9_-]{0,31}$')
   self.assertEqual(command['description']['x-maxUtf8Bytes'],256)
   self.assertEqual(schemas['Cortex_src_domain_services_remote_cli_CliCommandResult']['properties']['text']['x-maxUtf8Bytes'],16384)
   self.assertIn('same-session `command_id`',post['description'])
   event_get=paths['/apps/cortex/v1/remote/sessions/{id}/events']['get']
   self.assertEqual(event_get['x-event-data-schema']['$ref'],'#/components/schemas/Cortex_src_domain_services_remote_cli_RemoteCliEvent')
   event_schema=schemas['Cortex_src_domain_services_remote_cli_RemoteCliEvent']
   event_contract=event_schema['allOf'][-1]
   self.assertEqual(event_contract['if']['properties']['kind']['const'],'progress')
   self.assertEqual(event_schema['properties']['payload'],{})
   event_payload=event_contract['then']['properties']['payload']['oneOf']
   self.assertEqual(event_payload[0]['properties']['command_catalog']['$ref'],'#/components/schemas/Cortex_src_domain_services_remote_cli_CliCommandCatalog')
   self.assertEqual(event_payload[1]['properties']['turn_id'],post_payload[1]['properties']['turn_id'])
   self.assertIn({'type':'object','required':['command_result']},event_contract['else']['properties']['payload']['not']['anyOf'])
   self.assertIn('cli_command_result_v1',event_get['description'])

class CortexRemoteChatBindingDocsTests(unittest.TestCase):
 def test_required_nullable_cas_and_session_binding_docs(self):
  descriptions=json.loads((ROOT/'src/presentation/assets/descriptions.json').read_text())
  operation=descriptions['PUT /apps/cortex/v1/remote/sessions/{id}/chat']
  request=operation['requestBody']['content']['application/json']['schema']
  self.assertEqual(request['required'],['chat_session_id','expected_chat_session_id'])
  self.assertFalse(request['additionalProperties'])
  self.assertEqual(request['properties']['chat_session_id']['format'],'uuid')
  expected=request['properties']['expected_chat_session_id']
  self.assertEqual(expected['anyOf'],[{'type':'string','format':'uuid'},{'type':'null'}])
  self.assertIn('1064',operation['responses']['409']['description'])
  self.assertEqual(operation['x-discovery-gaps'],[])
  self.assertIn('nullable `chat_session_id`',descriptions['GET /apps/cortex/v1/remote/sessions']['description'])
  spec=json.loads((ROOT/'src/presentation/assets/openapi.json').read_text())
  path='/apps/cortex/v1/remote/sessions/{id}/chat'
  generated=spec['paths'][path]['put']
  generated_body=generated['requestBody']['content']['application/json']['schema']
  self.assertEqual(generated_body['properties']['expected_chat_session_id']['anyOf'],expected['anyOf'])
  self.assertEqual(generated_body['required'],request['required'])
  self.assertIn('409',generated['responses'])
  child_path='/apps/cortex/v1/remote/sessions/{remote_session_id}/outputs/{chat_session_id}/{output_id}/children/{child_id}'
  child=spec['paths'][child_path]['get']
  child_schema=child['responses']['200']['content']['application/json']['schema']['properties']['data']
  self.assertEqual(child_schema['$ref'],'#/components/schemas/Cortex_src_domain_services_agent_runs_ChildRun')
  self.assertEqual(child['x-discovery-gaps'],[])
  session=spec['paths']['/apps/cortex/v1/remote/sessions']['get']['responses']['200']['content']['application/json']['schema']['properties']['data']['properties']['sessions']['items']['properties']
  self.assertEqual(session['chat_session_id']['anyOf'],expected['anyOf'])
  session_item=spec['paths']['/apps/cortex/v1/remote/sessions']['get']['responses']['200']['content']['application/json']['schema']['properties']['data']['properties']['sessions']['items']
  self.assertIn('chat_session_id',session_item['required'])
  list_params={p['name']:p for p in spec['paths']['/apps/cortex/v1/chats']['get']['parameters']}
  for name in ('top_level_only','remote_controlled_only'):
   self.assertEqual(list_params[name]['schema']['default'],False)
  child=spec['paths']['/apps/cortex/v1/remote/sessions/{session_id}/children']['post']
  self.assertFalse(any(p['name']=='chat_origin' for p in child.get('parameters',[])))
  events=spec['paths']['/apps/cortex/v1/remote/sessions/{id}/events']
  self.assertIn('cli_command_result_v1',events['get']['description'])
  for field in ('command_id','turn_id','child_running','child_complete','elapsed_ms','expected_ms','notice_number'):
   self.assertIn(field,events['post']['description'])


class TasksDocsDiscoveryTests(unittest.TestCase):
 def test_grouped_tasks_api_routes_and_schemas_generate_cleanly(self):
  with tempfile.TemporaryDirectory(prefix='tasks-doc-test-') as tmp:
   root=pathlib.Path(tmp)
   (root/'scripts').mkdir()
   (root/'src/core').mkdir(parents=True)
   (root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py')
   shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for f in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/f,root/'src/core'/f)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   tasks_api=root/'tasks/tasks_api/src/presentation/api'
   tasks_api.mkdir(parents=True)
   (tasks_api/'tasks.rs').write_text('pub struct CreateTaskRequest { pub title: String }\npub async fn create_task(Json(b): Json<CreateTaskRequest>) -> Result<(), ()> { Ok(()) }\n')
   (tasks_api/'mod.rs').write_text('''pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(system::health))
        .route("/ready", get(system::ready))
        .route("/version", get(system::version))
        .route("/logs/stream", get(logs::stream))
        .route("/public/tasks/{public_share_id}", get(tasks::get_public_task))
        .route("/workspaces/{workspace_id}/tasks", post(tasks::create_task))
}
''')
   res=subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root),'--path-prefix','/apps/tasks/v1'],capture_output=True,text=True)
   self.assertEqual(res.returncode,0,res.stderr)
   spec=json.loads((root/'src/presentation/assets/openapi.json').read_text())
   paths=spec['paths']
   self.assertEqual(paths['/apps/tasks/v1/version']['get']['security'],[])
   self.assertEqual(paths['/apps/tasks/v1/public/tasks/{public_share_id}']['get']['security'],[])
   self.assertEqual(paths['/apps/tasks/v1/logs/stream']['get']['x-access-level'],'administrator')
   self.assertEqual(paths['/apps/tasks/v1/workspaces/{workspace_id}/tasks']['post']['x-access-level'],'session')
   self.assertEqual(spec['components']['schemas']['TasksVersionData']['properties']['app_id']['const'],'tasks')


class ParallaxDocsDiscoveryTests(unittest.TestCase):
 def test_grouped_parallax_api_routes_and_schemas_generate_cleanly(self):
  with tempfile.TemporaryDirectory(prefix='parallax-doc-test-') as tmp:
   root=pathlib.Path(tmp)
   (root/'scripts').mkdir()
   (root/'src/core').mkdir(parents=True)
   (root/'src/presentation/assets').mkdir(parents=True)
   shutil.copy(ROOT/'scripts/generate_docs.py',root/'scripts/generate_docs.py')
   shutil.copy(ROOT/'Cargo.toml',root/'Cargo.toml')
   for f in ['defaults.json','apps.json']:shutil.copy(ROOT/'src/core'/f,root/'src/core'/f)
   shutil.copy(ROOT/'src/presentation/assets/gateway_contracts.json',root/'src/presentation/assets/gateway_contracts.json')
   parallax_api=root/'parallax/parallax_api/src/presentation/api'
   parallax_api.mkdir(parents=True)
   (parallax_api/'mod.rs').write_text('''pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(system::health))
        .route("/ready", get(system::ready))
        .route("/version", get(system::version))
        .route("/logs/stream", get(logs::stream))
        .route("/downloads/android", get(downloads::android_metadata).head(downloads::android_metadata).options(downloads::options_handler))
        .route("/downloads/android/apk", get(downloads::android_apk_download).head(downloads::android_apk_download).options(downloads::options_handler))
        .route("/admin/releases", get(downloads::admin_list_releases).post(downloads::admin_upload_release))
        .route("/devices", get(devices::list_devices).post(devices::enroll_device))
        .route("/devices/{device_id}/events", get(devices::events_stream))
        .route("/sessions", get(sessions::list_sessions).post(sessions::create_session))
        .route("/me/settings", get(user_settings::get_settings).patch(user_settings::update_settings))
}
''')
   res=subprocess.run(['python3',str(root/'scripts/generate_docs.py'),'--workspace',str(root),'--path-prefix','/apps/parallax/v1'],capture_output=True,text=True)
   self.assertEqual(res.returncode,0,res.stderr)
   spec=json.loads((root/'src/presentation/assets/openapi.json').read_text())
   paths=spec['paths']
   self.assertEqual(paths['/apps/parallax/v1/version']['get']['security'],[])
   self.assertEqual(paths['/apps/parallax/v1/downloads/android']['get']['security'],[])
   self.assertEqual(paths['/apps/parallax/v1/downloads/android/apk']['head']['security'],[])
   self.assertEqual(paths['/apps/parallax/v1/downloads/android/apk']['options']['security'],[])
   self.assertEqual(paths['/apps/parallax/v1/logs/stream']['get']['x-access-level'],'administrator')
   self.assertEqual(paths['/apps/parallax/v1/admin/releases']['post']['x-access-level'],'administrator')
   self.assertEqual(paths['/apps/parallax/v1/devices']['get']['x-access-level'],'session')
   self.assertEqual(paths['/apps/parallax/v1/devices/{device_id}/events']['get']['x-access-level'],'session')
   self.assertIn('text/event-stream',paths['/apps/parallax/v1/devices/{device_id}/events']['get']['responses']['200']['content'])
   self.assertEqual(paths['/apps/parallax/v1/sessions']['post']['x-access-level'],'session')
   self.assertEqual(paths['/apps/parallax/v1/me/settings']['patch']['x-access-level'],'session')
   self.assertEqual(spec['components']['schemas']['ParallaxVersionData']['properties']['app_id']['const'],'parallax')
   self.assertEqual(check_local_refs(spec),[])
   # Verify AS3.SECURITY.OPENAPI.01 sanitization on generated Parallax paths and schemas
   parallax_text=json.dumps({
    'paths':{k:v for k,v in paths.items() if k.startswith('/apps/parallax/v1')},
    'schemas':{k:v for k,v in spec['components']['schemas'].items() if k.startswith('Parallax')},
   }).lower()
   for banned in ('postgres','redis','supabase','couchdb','parallax_api_port','parallax_fsm_app_key','127.0.0.1','8115','8116'):
    self.assertNotIn(banned,parallax_text)
   self.assertIsNone(re.search(r'\bfsm\b',parallax_text))


if __name__=='__main__':unittest.main()
