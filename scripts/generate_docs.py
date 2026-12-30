#!/usr/bin/env python3
"""Central source-only route discovery. Never reads downstream OpenAPI endpoints.
Run from api_for_apps. Reads sibling sources without importing their applications.
Unknown contracts remain marked x-discovery-gaps. Central overrides can fill them.
"""
import ast,json,pathlib,re,argparse,hashlib,os
ROOT=pathlib.Path(__file__).resolve().parents[1]
def discover_workspace():
 env=os.environ.get('ASODYA_WORKSPACE')
 if env and pathlib.Path(env).is_dir():return pathlib.Path(env).resolve()
 snap=ROOT.parent/'accepted-snapshots'
 if snap.is_dir():return snap.resolve()
 def is_workspace(path):
  return (
   (path/'certifications_api').is_dir()
   or (path/'certifications'/'certifications_api').is_dir()
   or (path/'parallax'/'parallax_api').is_dir()
  )
 if is_workspace(ROOT.parent):return ROOT.parent.resolve()
 git_file=ROOT/'.git'
 if git_file.is_file():
  try:
   text=git_file.read_text().strip()
   if text.startswith('gitdir:'):
    gd=pathlib.Path(text[7:].strip())
    for cand in gd.parents:
     if is_workspace(cand):return cand.resolve()
  except Exception:pass
 for p in ROOT.parents:
  if is_workspace(p):return p.resolve()
 return ROOT.parent.resolve()
p=argparse.ArgumentParser();p.add_argument('--workspace',type=pathlib.Path,default=None);p.add_argument('--check',action='store_true');p.add_argument('--path-prefix',action='append',default=[],help='Refresh only selected central path prefixes and their referenced schemas; preserve other accepted contracts.');a=p.parse_args()
if a.workspace is None:a.workspace=discover_workspace()
if not a.workspace.is_dir():raise SystemExit(f"Workspace directory not found: {a.workspace}")
def source_hash(repo,extension):
 h=hashlib.sha256()
 for f in sorted(repo.rglob('*.'+extension)):
  if any(x.startswith('.') or x in ('build','dist','target','tests','docs','tools','__pycache__') for x in f.relative_to(repo).parts):continue
  h.update(str(f.relative_to(repo)).encode());h.update(b'\0');h.update(f.read_bytes());h.update(b'\0')
 return h.hexdigest()
OUT=ROOT/'src/presentation/assets/openapi.json';OVERRIDE=ROOT/'src/presentation/assets/descriptions.json';components={};operations={};gaps=[];seen=set()
CENTRAL_OUT=pathlib.Path(__file__).resolve().parents[1]/'src/presentation/assets/openapi.json'
previous=json.loads(OUT.read_text()) if OUT.exists() else json.loads(CENTRAL_OUT.read_text()) if CENTRAL_OUT.exists() else {}
def literal(n,default=None):
 try:return ast.literal_eval(n)
 except Exception:
  if isinstance(n,ast.JoinedStr) and all(isinstance(v,ast.Constant) for v in n.values):return ''.join(v.value for v in n.values)
  return default
def keywords(call):return {k.arg:literal(k.value) for k in call.keywords}
def schema(n):
 if n is None:return {}
 if isinstance(n,ast.Constant) and n.value is None:return {'type':'null'}
 if isinstance(n,ast.BinOp) and isinstance(n.op,ast.BitOr):return {'anyOf':[schema(n.left),schema(n.right)]}
 name=ast.unparse(n)
 if name in ('str','String','&str'):return {'type':'string'}
 if name in ('int','i64','u64','usize','i32'):return {'type':'integer'}
 if name in ('float','f64'):return {'type':'number'}
 if name=='bool':return {'type':'boolean'}
 if isinstance(n,ast.Subscript):
  typ=ast.unparse(n.value)
  if typ in ('Optional','Option'):return {'anyOf':[schema(n.slice),{'type':'null'}]}
  if typ in ('List','list','Vec'):return {'type':'array','items':schema(n.slice)}
  if typ in ('dict','Dict'):return {'type':'object','additionalProperties':True}
 if name in components:return {'$ref':'#/components/schemas/'+name}
 return {}
def register_models(tree,namespace):
 for node in tree.body:
  if not isinstance(node,ast.ClassDef):continue
  if not any('BaseModel' in ast.unparse(b) for b in node.bases):continue
  components.setdefault(node.name,{'type':'object','properties':{}})
 for node in tree.body:
  if not isinstance(node,ast.ClassDef) or node.name not in components:continue
  props={};required=[]
  for n in node.body:
   if not isinstance(n,ast.AnnAssign) or not isinstance(n.target,ast.Name):continue
   sc=schema(n.annotation);name=n.target.id
   if n.value is None:required.append(name)
   elif isinstance(n.value,ast.Call) and ast.unparse(n.value.func)=='Field':
    kw=keywords(n.value)
    if 'default' not in kw and 'default_factory' not in kw:required.append(name)
    for src,dst in [('min_length','minLength'),('max_length','maxLength'),('ge','minimum'),('le','maximum'),('pattern','pattern'),('description','description')]:
     if kw.get(src) is not None:sc[dst]=kw[src]
    if 'default' in kw:sc['default']=kw['default']
   else:sc['default']=literal(n.value)
   props[name]=sc
  components[node.name]={'type':'object','properties':props,**({'required':required} if required else {})}
def operation(app,path,method,summary,description,params,body,responses,source,ws=False,unknown=None,deprecated=False):
 if path in ('/docs','/scalar','/openapi.json') and app!='gateway':return
 path=re.sub(r'\{(\w+):path\}',r'{\1}',path)
 full=path if app=='gateway' else '/apps/'+app+'/v1'+('/' if not path.startswith('/') else '')+path
 if method=='websocket':method='get';ws=True
 key=(full,method.lower())
 if key in seen:return
 seen.add(key);security=[]
 defaults=json.loads((ROOT/'src/core/defaults.json').read_text());suffix=path
 import fnmatch
 def match(table):return any(fnmatch.fnmatchcase(suffix,x) for x in defaults.get(table,{}).get(app,{}).get(method.upper(),[]))
 admin='logs' in suffix.split('/') or match('ADMIN_PROTECTED_PROXY_ROUTES')
 if app!='gateway':level='administrator' if admin else 'session' if match('FORCE_AUTH_PROXY_ROUTES') else 'optional' if match('OPTIONAL_AUTH_PROXY_ROUTES') else 'public' if match('PUBLIC_PROXY_ROUTES') else 'session'
 else:level='administrator' if full.endswith('/logs/stream') or (full.endswith('/client-error') and method.lower()=='get') else 'session' if full.startswith(('/user/info/','/apps/support/')) else 'public'
 if level!='public':security=[{'SessionCookie':[]},{'AdminKey':[]}] if level=='administrator' else [{'SessionCookie':[]},{}] if level=='optional' else [{'SessionCookie':[]}]
 narrative=f'{summary}. This operation belongs to {app}. Send requests through the Asodya gateway at the path shown here. '
 narrative+= {'public':'The gateway allows anonymous access to this operation. The backend can apply additional validation.','optional':'Authentication is optional. Anonymous requests are forwarded without identity headers; when a valid sid session cookie is present, the gateway attaches verified identity headers.','session':'Use the sid session cookie. Mutable session requests also require the csrf cookie and matching X-CSRF-Token header.','administrator':'Administrative access is required before execution. Use the administrative credential or an authorized administrator session. Mutable session requests require CSRF validation.'}[level]
 if description:narrative+='\n\n'+description
 if ws:narrative+='\n\nThis endpoint upgrades to WebSocket. Use wss://api.asodya.com with the same path. Authorize before connecting. It streams live log entries and does not create a log archive.'
 op={'operationId':re.sub('[^a-zA-Z0-9_]','_',app+'_'+method+'_'+path),'tags':[app],'summary':summary,'description':narrative,'parameters':params,'responses':responses or {'default':{'description':'Response contract not declared in source; inspect the implementation.','content':{'application/json':{'schema':{}}}}},'security':security,'x-source':source,'x-access-level':level}
 if deprecated:op['deprecated']=True
 for param in re.findall(r'\{(\w+)\}',full):
  if not any(p['name']==param and p['in']=='path' for p in op['parameters']):op['parameters'].append({'name':param,'in':'path','required':True,'schema':{'type':'string'}})
 if level!='public' and method.lower() in ('post','put','patch','delete'):op['parameters'].append({'name':'X-CSRF-Token','in':'header','required':False,'schema':{'type':'string'},'description':'Required for cookie-authenticated mutation requests. Must equal the csrf cookie and session token. Administrative API-key calls bypass CSRF.'})
 if app=='reports' and path.startswith('/render_jobs'):
  op['description']+=' The caller must have a real user session. Client identity, administrator and Reports service headers cannot replace this session. Source access is checked before create and read; other users and legacy administrator jobs are not exposed through this route. There is no user cleanup operation.'
  for parameter in op['parameters']:
   if parameter.get('name')=='X-CSRF-Token':
    parameter['required']=True
    parameter['description']='Must match the csrf cookie and this user session. An administrative key does not bypass this check.'
 if body:op['requestBody']=body
 if ws:op['x-websocket']=True
 if unknown:op['x-discovery-gaps']=unknown;gaps.append({'path':full,'method':method,'gaps':unknown})
 curl_parts = [f"curl --request {method.upper()} 'https://api.asodya.com{full}'"]
 if level != 'public':
  curl_parts.append('--cookie "sid=<session>; csrf=<csrf>"')
  if method.lower() in ('post', 'put', 'patch', 'delete'):
   curl_parts.append('--header "X-CSRF-Token: <csrf>"')
 for p in op['parameters']:
  pname = p.get('name', '')
  if p.get('in') == 'header' and pname != 'X-CSRF-Token' and p.get('required'):
   val = p.get('schema', {}).get('example') or ('<etag>' if pname.lower() == 'if-match' else f"<{pname.lower()}>")
   curl_parts.append(f'--header "{pname}: {val}"')
 if body and 'application/json' in body.get('content', {}):
  curl_parts.append(f"--header \"Content-Type: application/json\" \\\n  --data '{json.dumps(example(body['content']['application/json']['schema']))}'")
 op['x-codeSamples'] = [{'lang': 'Shell', 'label': 'cURL', 'source': ' \\\n  '.join(curl_parts)}]
 operations.setdefault(full,{})[method.lower()]=op

def example(s):
 if '$ref' in s:return example(components.get(s['$ref'].split('/')[-1],{}))
 if 'anyOf' in s:return example(next((x for x in s['anyOf'] if x.get('type')!='null'),{}))
 if s.get('oneOf'):return example(s['oneOf'][0])
 if s.get('enum'):return s['enum'][0]
 if 'default' in s and s['default'] is not None:return s['default']
 if s.get('type')=='object':return {k:('user@example.com' if k=='email' else 'reports' if k=='app' else example(v)) for k,v in s.get('properties',{}).items()}
 if s.get('type')=='array':return []
 if s.get('type')=='integer':return 1
 if s.get('type')=='number':return 1.0
 if s.get('type')=='boolean':return True
 return 'example'

def infer_return(n):
 if isinstance(n,ast.Dict):
  props={}
  for k,v in zip(n.keys,n.values):
   if isinstance(k,ast.Constant) and isinstance(k.value,str):props[k.value]=infer_return(v)
  return {'type':'object','properties':props,'additionalProperties':True}
 if isinstance(n,ast.List):return {'type':'array','items':infer_return(n.elts[0]) if n.elts else {}}
 if isinstance(n,ast.Constant):
  if n.value is None:return {'type':'null'}
  if isinstance(n.value,bool):return {'type':'boolean','example':n.value}
  if isinstance(n.value,int):return {'type':'integer','example':n.value}
  if isinstance(n.value,str):return {'type':'string','example':n.value}
 if isinstance(n,ast.Call):
  name=ast.unparse(n.func)
  if name in components:return {'$ref':'#/components/schemas/'+name}
  for k in n.keywords:
   if k.arg=='content':return infer_return(k.value)
 return {}

def python_app(app,repo):
 files=[f for f in repo.rglob('*.py') if not any(x.startswith('.') or x in ('tests','docs','target','tools','build','dist','__pycache__') for x in f.relative_to(repo).parts)]
 trees=[]
 for f in files:
  try:t=ast.parse(f.read_text())
  except (SyntaxError,UnicodeError):continue
  trees.append((f,t));register_models(t,app)
 for f,t in trees:register_models(t,app)
 # Router prefixes are inferred statically. Cross-module include prefixes are resolved by imported symbol.
 prefix_by_symbol={};include_prefix={}
 for f,t in trees:
  imports={}
  for n in ast.walk(t):
   if isinstance(n,ast.ImportFrom):
    for alias in n.names:imports[alias.asname or alias.name]=alias.name
   if isinstance(n,ast.Assign) and isinstance(n.value,ast.Call) and ast.unparse(n.value.func).endswith('APIRouter'):
    for target in n.targets:
     if isinstance(target,ast.Name):prefix_by_symbol[(str(f),target.id)]=keywords(n.value).get('prefix') or ''
   if isinstance(n,ast.Call) and isinstance(n.func,ast.Attribute) and n.func.attr=='include_router' and n.args:
    name=ast.unparse(n.args[0]).split('.')[-1];prefix=keywords(n).get('prefix') or '';include_prefix[name]=prefix
 for f,t in trees:
  for n in ast.walk(t):
   if not isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef)):continue
   for dec in n.decorator_list:
    if not isinstance(dec,ast.Call) or not isinstance(dec.func,ast.Attribute) or not dec.args:continue
    method=dec.func.attr
    if method not in ('get','post','put','patch','delete','head','options','api_route','websocket'):continue
    raw=literal(dec.args[0]);
    if not isinstance(raw,str):continue
    router=ast.unparse(dec.func.value);prefix=prefix_by_symbol.get((str(f),router),'')+''
    prefix=include_prefix.get(router,'')+prefix
    if app=='gateway':
     prefix={'user_info_v1':'/user/info/v1','user_sync_v1':'/user/sync/v1','hello_user_v1':'/user/v1','hello_apps_v1':'/apps/api/v1','exchange_app_route_v1':'/apps/api/v1','telemetry_router':'/apps/api/v1','support_v1':'/apps/support/v1','waitlist_router':'/apps/certifications/v1'}.get(router,prefix)
     if router=='apps_proxy_v1':continue
    path=prefix+raw;kw=keywords(dec);params=[];body=None;unknown=[]
    args=n.args.args;defaults=[None]*(len(args)-len(n.args.defaults))+list(n.args.defaults)
    for arg,default in zip(args,defaults):
     name=arg.arg;ann=ast.unparse(arg.annotation) if arg.annotation else '';sc=schema(arg.annotation)
     if name in ('self','request','response','background_tasks') or ann in ('Request','Response','BackgroundTasks','RedisAdapter','WebSocket'):continue
     if isinstance(default,ast.Call) and any(x in ast.unparse(default.func) for x in ('Depends','Security')):continue
     if ann in components:
      body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/'+ann},'example':example(components[ann])}}};continue
     if 'UploadFile' in ann or isinstance(default,ast.Call) and ast.unparse(default.func)=='File':body={'required':True,'content':{'multipart/form-data':{'schema':{'type':'object','properties':{name:{'type':'string','format':'binary'}}}}}};continue
     where='path' if '{'+name+'}' in path else 'query';param={'name':name,'in':where,'required':where=='path' or default is None,'schema':sc}
     if isinstance(default,ast.Call):
      dk=keywords(default)
      if dk.get('alias'):param['name']=dk['alias']
      for src,dst in [('ge','minimum'),('le','maximum'),('min_length','minLength'),('max_length','maxLength')]:
       if dk.get(src) is not None:sc[dst]=dk[src]
     params.append(param)
    status=kw.get('status_code');
    if status is None:
     # Resolve common FastAPI status constants without importing service code.
     for k in dec.keywords:
      if k.arg=='status_code':
       match=re.search(r'HTTP_(\d+)',ast.unparse(k.value));status=int(match.group(1)) if match else None
    status=status or 200
    response_schema=None
    for k in dec.keywords:
     if k.arg=='response_model':response_schema=schema(k.value)
    responses={str(status):{'description':'Successful operation.','content':{'application/json':{'schema':response_schema or {}}}},'403':{'description':'Authentication or permission requirement not satisfied.'},'422':{'description':'Request validation failed.'}}
    if response_schema is None:
     response_schema=schema(n.returns)
     inferred=[infer_return(x.value) for x in ast.walk(n) if isinstance(x,ast.Return) and x.value is not None]
     inferred=[x for x in inferred if x]
     if inferred:response_schema=inferred[0] if len(inferred)==1 else {'anyOf':inferred}
     if response_schema:responses[str(status)]['content']['application/json']['schema']=response_schema
     else:unknown.append('Dynamic response shape: source has no declared model or directly inspectable return object.')
    if any(isinstance(x,ast.Await) and isinstance(x.value,ast.Call) and ast.unparse(x.value.func).endswith('.json') for x in ast.walk(n)) and body is None:unknown.append('Request JSON is read dynamically; central schema override required.')
    methods=kw.get('methods') or [method]
    for meth in methods:operation(app,path,meth.lower(),kw.get('summary') or n.name.replace('_',' ').capitalize(),kw.get('description') or ast.get_docstring(n) or '',params.copy(),body,responses,str(f.relative_to(a.workspace))+':'+str(n.lineno),method=='websocket',unknown)

def rust_schema(typ):
 typ=typ.strip().replace('serde_json::','')
 if typ.startswith('Option<'):return {'anyOf':[rust_schema(typ[7:-1]),{'type':'null'}]}
 if typ.startswith('Vec<'):return {'type':'array','items':rust_schema(typ[4:-1])}
 if typ.startswith('Paged<'):return {'type':'object','properties':{'items':{'type':'array','items':rust_schema(typ[6:-1])}},'additionalProperties':True}
 if typ in ('String','str','Uuid'):return {'type':'string'}
 if typ in ('i64','u64','usize','i32','u32','u8','u16','i8','i16'):return {'type':'integer'}
 if typ in ('f64','f32'):return {'type':'number'}
 if typ=='bool':return {'type':'boolean'}
 if typ in ('I18nText',):return {'type':'object','additionalProperties':True}
 if typ.startswith('BTreeMap<String,') or typ.startswith('HashMap<String,'):
  inner=typ[typ.find(',')+1:-1].strip()
  return {'type':'object','additionalProperties':rust_schema(inner) if inner else True}
 if 'HashMap<' in typ or 'BTreeMap<' in typ:return {'type':'object','additionalProperties':True}
 base=typ.split('::')[-1]
 if base in components:return {'$ref':'#/components/schemas/'+base}
 if typ in components:return {'$ref':'#/components/schemas/'+typ}
 return {}
def rust_block(text,start,left='{',right='}'):
 depth=1;i=start;quoted=False
 while i<len(text) and depth:
  if text[i]=='"' and (i==0 or text[i-1]!='\\'):quoted=not quoted
  if not quoted:
   if text[i]==left:depth+=1
   elif text[i]==right:depth-=1
  i+=1
 return text[start:i-1],i

def rust_field_rows(body):
 rows=[];attrs=''
 for line in body.splitlines():
  line=line.strip()
  if line.startswith('#['):attrs+=line;continue
  match=re.match(r'(?:pub\s+)?(\w+):\s*(.+),?$',line)
  if not match:continue
  name,typ=match.groups();typ=typ.rstrip(',').strip()
  if re.search(r'\b(?:skip|skip_serializing)\b\s*(?!=)',attrs):attrs='';continue
  rename=re.search(r'rename\s*=\s*"([^"]+)"',attrs)
  if rename:name=rename[1]
  rows.append((name,typ,attrs))
  attrs=''
 return rows

def rust_models(repo, source="engine/src"):
 texts=[];flatten_fields={};enum_declarations=[];tagged_enum_names=set()
 for f in (repo/source).rglob('*.rs'):
  text=f.read_text();texts.append((f,text))
  for m in re.finditer(r'(?:pub\s+)?struct (\w+)(?:<[^>]+>)?\s*\{',text):components.setdefault(m.group(1),{'type':'object'})
  if source == 'engine/src':
   for m in re.finditer(r'(?P<attrs>(?:(?:#\[[^\]]*\]|///[^\n]*)\s*)*)(?:pub\s+)?enum\s+(?P<name>\w+)(?:<[^>]+>)?\s*\{',text):
    attrs=m['attrs']
    # Reports' tagged ToSchema enums can be represented as exact JSON variants.
    # Leave unrelated/untagged enums under their existing explicit contracts.
    if 'ToSchema' not in attrs or not re.search(r'\btag\s*=\s*"',attrs):continue
    body,end=rust_block(text,m.end());enum_declarations.append((m['name'],attrs,body,f))
    tagged_enum_names.add(m['name']);components.setdefault(m['name'],{})
 for f,text in texts:
  for m in re.finditer(r'(?:pub\s+)?struct (\w+)(?:<[^>]+>)?\s*\{',text):
   end=text.find('\n}',m.end());body=text[m.end():end];props={};required=[];doc=[]
   struct_prefix=text[:m.start()]
   serde_attr=re.search(r'#\[serde\(([^]]*)\)\]\s*$',struct_prefix)
   field_attrs=''
   for line in body.splitlines():
    line=line.strip()
    if line.startswith('///'):doc.append(line[3:].strip());continue
    if line.startswith('#['):field_attrs+=line;continue
    fm=re.match(r'(?:pub\s+)?(\w+):\s*(.+),?$',line)
    if not fm:continue
    k,typ=fm.groups();typ=typ.rstrip(',').strip();attrs_for_field=field_attrs;field_attrs=''
    if re.search(r'\b(?:skip|skip_serializing)\b\s*(?!=)', attrs_for_field):doc=[];continue
    rename=re.search(r'rename\s*=\s*"([^"]+)"',attrs_for_field)
    if rename:k=rename[1]
    if 'flatten' in attrs_for_field and typ.split('::')[-1].strip() in tagged_enum_names:
     flatten_fields.setdefault(m.group(1),[]).append((k,typ))
     doc=[];continue
    sc=rust_schema(typ)
    if doc:sc['description']=' '.join(doc)
    if not typ.startswith('Option<') and 'default' not in attrs_for_field:required.append(k)
    props[k]=sc;doc=[]
   model={'type':'object','properties':props,**({'required':required}if required else {})}
   if serde_attr and 'deny_unknown_fields' in serde_attr.group(1):model['additionalProperties']=False
   components[m.group(1)]=model
 for name,attrs,body,f in enum_declarations:
  tag=re.search(r'\btag\s*=\s*"([^"]+)"',attrs)
  content=re.search(r'\bcontent\s*=\s*"([^"]+)"',attrs)
  rename_all=re.search(r'rename_all\s*=\s*"([^"]+)"',attrs)
  variants=[];cursor=0;unsupported=False
  pattern=re.compile(r'(?P<attrs>(?:#\[[^\]]*\]\s*)*)(?P<name>\w+)\s*(?:\{(?P<fields>[^{}]*)\})?\s*,?')
  while cursor<len(body):
   if body[cursor].isspace() or body[cursor]==',':cursor+=1;continue
   vm=pattern.match(body,cursor)
   if not vm:unsupported=True;break
   cursor=vm.end();vattrs=vm['attrs'];vname=vm['name'];explicit=re.search(r'rename\s*=\s*"([^"]+)"',vattrs)
   if explicit:vname=explicit[1]
   elif rename_all and rename_all.group(1)=='snake_case':vname=re.sub(r'(?<!^)(?=[A-Z])','_',vname).lower()
   elif rename_all and rename_all.group(1)=='camelCase':vname=vname[0].lower()+vname[1:]
   variants.append((vname,vm['fields']))
  if content:
   unsupported=True
  if unsupported or not variants:
   components[name]={'x-discovery-gaps':['Rust enum representation needs central review.']}
   continue
  one_of=[]
  for variant,fields in variants:
   props={tag.group(1):{'type':'string','enum':[variant]}};required=[tag.group(1)]
   bad=False
   for field,typ,field_attrs in rust_field_rows(fields or ''):
    if 'flatten' in field_attrs:bad=True;continue
    props[field]=rust_schema(typ)
    if not typ.startswith('Option<') and 'default' not in field_attrs:required.append(field)
   item={'type':'object','properties':props,'required':required}
   if bad:item.setdefault('x-discovery-gaps',[]).append('Flattened enum variant fields need central review.')
   one_of.append(item)
  model={'oneOf':one_of,'discriminator':{'propertyName':tag.group(1)}}
  if 'x-discovery-gaps' in components.get(name,{}):model['x-discovery-gaps']=components[name]['x-discovery-gaps']
  components[name]=model
 for name,fields in flatten_fields.items():
  parent=components.get(name)
  if not parent:continue
  alternatives=[{'type':'object','properties':dict(parent.get('properties',{})),'required':list(parent.get('required',[]))}]
  failed=[]
  for _field,typ in fields:
   ref=typ.split('::')[-1].strip()
   shape=components.get(ref)
   if shape and isinstance(shape.get('oneOf'),list):choices=shape['oneOf']
   elif shape and shape.get('type')=='object':choices=[shape]
   else:
    failed.append(f'Cannot resolve serde flatten schema {ref}.');continue
   merged=[]
   for base_model in alternatives:
    for choice in choices:
     props=dict(base_model.get('properties',{}));collision=set(props)&set(choice.get('properties',{}))
     if collision:
      failed.append('Flattened property collision: '+', '.join(sorted(collision)));continue
     props.update(choice.get('properties',{}))
     req=list(dict.fromkeys(base_model.get('required',[])+choice.get('required',[])))
     merged.append({'type':'object','properties':props,**({'required':req}if req else {})})
   alternatives=merged
  if failed:
   parent.setdefault('x-discovery-gaps',[]).extend(failed)
  elif alternatives:
   components[name]={'oneOf':alternatives}
 return texts

def rust_reports(repo):
 f=repo/'engine/src/presentation/api/server.rs'
 if not f.exists():return
 text=f.read_text();bindings={};source_texts=rust_models(repo);handlers={}
 if any('pub struct UserRenderJobResponse' in text and '#[serde(flatten)]' in text for _,text in source_texts):
  components['UserRenderJobResponse']={'allOf':[
   {'$ref':'#/components/schemas/RenderJob'},
   {'type':'object','properties':{'fields':{'type':'array','items':{'$ref':'#/components/schemas/FieldInfo'}}},'required':['fields']}
  ]}
 for sf,st in source_texts:
  if '/presentation/api/' not in str(sf):continue
  for hm in re.finditer(r'pub async fn (\w+)\s*\((.*?)\)\s*->[^\{]+\{',st,re.S):handlers[hm.group(1)]=(hm.group(2),st[max(0,st.rfind('#[utoipa::path(',0,hm.start())):hm.start()])
 for m in re.finditer(r'let\s+(\w+)\s*=\s*([^;]+);',text,re.S):bindings[m.group(1)]=m.group(2)
 def chunks(text):
  for match in re.finditer(r'\.route\(\s*"([^"]+)"\s*,',text):
   start=match.end();depth=1;i=start;quote=False
   while i<len(text) and depth:
    if text[i]=='"' and (i==0 or text[i-1]!='\\'):quote=not quote
    if not quote:
     if text[i]=='(':depth+=1
     if text[i]==')':depth-=1
    i+=1
   yield match.group(1),text[start:i-1],match.start()
 boundary=text.find('pub fn router');boundary=boundary if boundary>=0 else text.find('pub fn build');boundary=text.find('.route("/openapi.json"') if boundary<0 else boundary
 for path,expr,pos in chunks(text):
  expr=bindings.get(expr.strip(),expr);methods=re.findall(r'\b(get|post|put|patch|delete|head|options)\(',expr)
  if not methods:gaps.append({'source':str(f),'route':path,'gaps':['Unresolved Rust method expression: '+expr[:80]]});continue
  path=re.sub(r':([A-Za-z_]\w*)',r'{\1}',path)
  prefixes=[''] if pos>=boundary else ['/projects/{project}/admin','/admin/projects/{project}']
  for prefix in prefixes:
   for method in set(methods):
    if prefix.startswith('/projects/') and method=='get' and path in ('/schemas','/grants','/calculations','/reports/{report}/datasets/{dataset}/snapshots'):continue
    hm=re.search(r'\b'+method+r'\((?:\w+::)*([a-zA-Z_]\w*)',expr)
    signature,annotation=handlers.get(hm.group(1) if hm else '',('',''))
    body_match=re.search(r'Json<([^>]+)>',signature);body=None;params=[];unknown=[]
    if body_match:
     sc=rust_schema(body_match.group(1));body={'required':True,'content':{'application/json':{'schema':sc,'example':example(sc)}}}
    query_match=re.search(r'Query<([^>]+)>',signature)
    if query_match:
     model=components.get(query_match.group(1),{})
     params=[{'name':k,'in':'query','required':k in model.get('required',[]),'schema':v} for k,v in model.get('properties',{}).items()]
    summary_match=re.search(r'summary\s*=\s*"([^"]+)"',annotation)
    desc_match=re.search(r'description\s*=\s*"([^"]+)"',annotation)
    responses={}
    for rm in re.finditer(r'status\s*=\s*(\d+)\s*,\s*description\s*=\s*"([^"]+)"(?:\s*,\s*body\s*=\s*([^\)]+))?',annotation):
     status,desc,typ=rm.groups();responses[status]={'description':desc}
     if typ:responses[status]['content']={'application/json':{'schema':rust_schema(typ.strip()),'example':example(rust_schema(typ.strip()))}}
    full_path=prefix+path
    if not responses and (full_path=='/projects/{project}/items' and method=='post' or full_path=='/items/{id}' and method in ('get','patch') or full_path=='/items/{id}/dataset' and method=='put'):
     ok_code='201' if full_path=='/projects/{project}/items' else '200'
     responses={ok_code:{'description':'Owner report item detail.','content':{'application/json':{'schema':rust_schema('OwnerItemDetail'),'example':example(rust_schema('OwnerItemDetail'))}}},'401':{'description':'Unauthorized'},'403':{'description':'Forbidden'},'404':{'description':'Project, template, or item not found'},'409':{'description':'ETag precondition or duplicate idempotency key conflict'}}
    elif not responses and full_path=='/items/{id}' and method=='delete':
     responses={'200':{'description':'Owner report item deleted.','content':{'application/json':{'schema':rust_schema('DeleteOwnerItemOutcome'),'example':example(rust_schema('DeleteOwnerItemOutcome'))}}},'401':{'description':'Unauthorized'},'403':{'description':'Forbidden'},'404':{'description':'Item not found'},'409':{'description':'Delete requires confirmation query (?confirm=true) when referenced'}}
    if not responses:unknown.append('Dynamic Rust response shape requires central review.')
    if full_path.startswith('/render_jobs'):
     if method=='get':responses.setdefault('409',{'description':'source_changed: the current authorized source no longer matches the captured fields and rows, or now exceeds the full-source limits.'})
     if method=='post':
      responses.setdefault('429',{'description':'Four active user jobs; wait until the earliest expiry.'})['headers']={'Retry-After':{'schema':{'type':'integer'},'description':'Seconds until the earliest active job expires.'}}
      responses.setdefault('400',{'description':'Invalid source, filter, template, dimensions, TTL, incomplete dataset, or dataset exceeds 1000 rows or 1 MiB.'})
      if 'CreateUserRenderJobInput' in components:components['CreateUserRenderJobInput']['additionalProperties']=False
      if body:
       body['content']['application/json']['example']={
        'template_id':'published-template-id','template_version':1,
        'source':{'project':'example-project','report':'example-report','dataset':'example-dataset','filters':{'f.region':'west'},'lang':'en'},
        'mapping':{'x':['category'],'y':['value']},'config':{},'width':800,'height':480,'scale':2,'ttl_seconds':900
       }
      if 'RenderJobSource' in components:
       components['RenderJobSource']['additionalProperties']=False
       properties=components['RenderJobSource'].setdefault('properties',{})
       properties['lang']={'anyOf':[{'type':'string','enum':['en','pt-BR','th']},{'type':'null'}]}
       properties['filters']={'type':'object','maxProperties':32,'additionalProperties':{'type':'string','maxLength':2048},'description':'Complete f.<field> filter keys, unchanged from the dataset query.'}
    operation('reports',full_path,method,summary_match.group(1) if summary_match else method.upper()+' '+path,desc_match.group(1) if desc_match else 'Reports operation discovered directly from route registration and handler source.',params,body,responses or None,str(f.relative_to(a.workspace))+':'+str(text[:pos].count('\n')+1),unknown=unknown)

def rust_annotations(repo):
 if not (repo/'lib/presentation/mod.rs').exists():return
 # Namespace the selected service models; common names such as Query must not
 # overwrite contracts belonging to Reports or another registered service.
 import copy
 before=copy.deepcopy(components)
 rust_models(repo,'lib')
 selected_names=['Field','Draft','Translation','WritePost','Query','Edit','Create','ItemWrite','ItemPatch','RoomPatch','PreparedCertificationInput','PreparedCertificationSourceInput','PreparedCertificationConfigInput','RegisterReportReferenceInput','ReportDeletePreview','CreatedReportPreview','DeleteNoteOutcome','FailedReportDeletion','ReusedReportWarning']
 selected={k:copy.deepcopy(components[k]) for k in selected_names if k in components}
 def get_refs(val):
  if isinstance(val,dict):
   ref=val.get('$ref','')
   if ref.startswith('#/components/schemas/'):yield ref.rsplit('/',1)[-1]
   for v in val.values():yield from get_refs(v)
  elif isinstance(val,list):
   for item in val:yield from get_refs(item)
 queue=list(selected.keys())
 while queue:
  model_name=queue.pop()
  for ref_name in get_refs(selected[model_name]):
   if ref_name not in selected and ref_name in components:
    selected[ref_name]=copy.deepcopy(components[ref_name]);queue.append(ref_name)
 components.clear();components.update(before)
 def namespace(value):
  if isinstance(value,dict):
   return {k:('#/components/schemas/Annotations'+v.rsplit('/',1)[-1] if k=='$ref' and v.rsplit('/',1)[-1] in selected else namespace(v)) for k,v in value.items()}
  if isinstance(value,list):return [namespace(x) for x in value]
  return value
 for name,model in selected.items():components['Annotations'+name]=namespace(model)
 for f in sorted((repo/'lib/presentation').glob('*.rs')):
  text=f.read_text()
  for match in re.finditer(r'\.route\(\s*"([^"]+)"\s*,',text):
   path=match[1];i=match.end();start=i;depth=1
   while i<len(text) and depth:
    if text[i]=='(':depth+=1
    elif text[i]==')':depth-=1
    i+=1
   expr=text[start:i-1]
   for method in re.findall(r'\b(get|head|post|put|patch|delete)\(',expr):
    if path in ('/posts','/posts/{key}','/admin/posts/{id}','/admin/posts/{id}/publish','/admin/images','/admin/images/{key}'):continue
    params=[];body=None
    if path=='/notes':params=[{'name':k,'in':'query','required':False,'schema':{'type':'integer' if k=='limit' else 'string'}} for k in ('q','author_id','language','tag','project_id','cursor','limit','browse_token')]
    elif path=='/notes/{note_id}':params=[{'name':'view','in':'query','schema':{'type':'string'}},{'name':'language','in':'query','schema':{'type':'string'}}]
    elif path in ('/public/authors/{author_id}/projects','/projects','/admin/projects','/tasks'):params=[{'name':k,'in':'query','schema':{'type':'integer' if k=='limit' else 'string'}} for k in ('cursor','limit')]
    elif path=='/models':params=[{'name':'platform','in':'query','schema':{'type':'string'}},{'name':'language','in':'query','schema':{'type':'string'}}]
    elif path=='/links/preview':params=[{'name':'url','in':'query','required':True,'schema':{'type':'string','format':'uri'}}]
    elif path in ('/transcriptions/{run_id}/events','/content_jobs/{job_id}/events'):params=[{'name':'after','in':'query','schema':{'type':'string'}}]
    elif path=='/model_downloads/{download_id}/content':params=[{'name':'Range','in':'header','required':False,'schema':{'type':'string'}}]
    elif path in ('/downloads/android/apk','/downloads/linux-x64/tar.gz') and method in ('get','head'):
     params=[{'name':'Range','in':'header','required':False,'schema':{'type':'string'},'description':'Optional byte range. A satisfiable range returns 206; an unsatisfiable range returns 416.'}]
    model='Create' if path=='/instant/{code}' and method=='put' else 'RoomPatch' if path=='/instant/{code}' and method=='patch' else 'ItemWrite' if path.endswith('/items') and method=='post' else 'ItemWrite' if path=='/instant/{code}/items/{id}' and method=='put' else 'ItemPatch' if path=='/instant/{code}/items/{id}' and method=='patch' else 'Draft' if path=='/admin/schemas' and method=='post' else 'PreparedCertificationInput' if path.endswith('/certifications/prepared') and method=='post' else 'RegisterReportReferenceInput' if path=='/notes/{note_id}/reports' and method=='post' else None
    if model:body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Annotations'+model}}}}
    if path=='/waitlist':body={'required':True,'content':{'application/json':{'schema':{'type':'object','required':['email'],'properties':{'email':{'type':'string','format':'email'},'message':{'type':'string','maxLength':2000}}}}}}
    if path=='/admin/catalog' and method=='put':body={'required':True,'content':{'application/json':{'schema':{'type':'object','description':'Normalized owners, channels, languages and topics collections.','properties':{key:{'type':'array','items':{'type':'object','properties':props,'required':list(props)}} for key,props in [('owners',{'id':{'type':'string'},'display_name':{'type':'string'}}),('channels',{'id':{'type':'string'},'name':{'type':'string'}}),('topics',{'id':{'type':'string'},'name':{'type':'string'}}),('languages',{'code':{'type':'string'},'label':{'type':'string'}})]}}}}}
    if path=='/transcriptions/voice' and method=='post':
     body={'required':True,'content':{'audio/wav':{'schema':{'type':'string','format':'binary'},'description':'Raw WAV audio up to 20,000,000 bytes.'}}}
    elif method=='put' and path.endswith('/content') and '/files/' in path:
     body={'required':True,'content':{'application/octet-stream':{'schema':{'type':'string','format':'binary'}}}}
    elif method in ('post','put','patch') and not body and path!='/admin/schemas/{name}/versions/{version}/publish':
     body={'required':True,'content':{'application/json':{'schema':{'type':'object','additionalProperties':True}}}}
    sse=method=='get' and (path=='/logs/stream' or path.endswith('/events'))
    binary=method in ('get','head') and (path in ('/downloads/android/apk','/downloads/linux-x64/tar.gz') or path.startswith('/media/') or path.endswith('/content') or re.fullmatch(r'/instant/\{[^}]+\}/files/\{[^}]+\}',path) is not None)
    if sse:
     responses={'200':{'description':'Server-sent events stream.','content':{'text/event-stream':{'schema':{'type':'string'},'example':'id: 1\ndata: {}\n\n'}}},'401':{'description':'Authentication required.'},'404':{'description':'Resource missing or not owned by caller.'}}
    elif path=='/me/model_downloads/{download_id}/content':
     responses={'200':{'description':'Full model artifact stream.','content':{'application/octet-stream':{'schema':{'type':'string','format':'binary'}}}},'206':{'description':'Partial range model artifact stream.'},'416':{'description':'Requested byte range not satisfiable.'},'401':{'description':'Authentication required.'},'404':{'description':'Download missing or expired.'}}
    elif path in ('/downloads/android','/downloads/linux-x64') and method=='get':
     artifact='/downloads/android/apk' if path=='/downloads/android' else '/downloads/linux-x64/tar.gz'
     responses={'200':{'description':'Public app release availability. Unavailable releases have null version, filename, size_bytes, and sha256.','content':{'application/json':{'schema':{'type':'object','required':['available','version','filename','size_bytes','sha256','download_path'],'properties':{'available':{'type':'boolean'},'version':{'type':['string','null']},'filename':{'type':['string','null']},'size_bytes':{'type':['integer','null'],'format':'int64'},'sha256':{'type':['string','null']},'download_path':{'type':'string','enum':[artifact]}}}}}},'503':{'description':'Release configuration or verified artifact storage is unavailable.'}}
    elif path in ('/downloads/android/apk','/downloads/linux-x64/tar.gz') and method in ('get','head'):
     media='application/vnd.android.package-archive' if path.endswith('/apk') else 'application/gzip'
     common={'Content-Type':{'description':'Artifact media type.','schema':{'type':'string','example':media}},'Content-Length':{'description':'Selected representation length in bytes.','schema':{'type':'integer','format':'int64'}},'ETag':{'description':'SHA-256 entity tag.','schema':{'type':'string'}},'Accept-Ranges':{'description':'Byte range support.','schema':{'type':'string','example':'bytes'}},'Content-Disposition':{'description':'Attachment filename.','schema':{'type':'string'}}}
     partial={**common,'Content-Range':{'description':'Byte interval and complete artifact size for a partial response.','schema':{'type':'string','example':'bytes 0-0/12345'}}}
     responses={'200':{'description':'Complete verified release artifact. HEAD returns the same headers without a body.','headers':common},'206':{'description':'Verified artifact byte range. HEAD returns the corresponding headers without a body.','headers':partial},'404':{'description':'Release is not configured or artifact is unavailable.'},'416':{'description':'Requested byte range is not satisfiable.','headers':{'Content-Range':{'description':'Unsatisfied range and complete artifact size.','schema':{'type':'string','example':'bytes */12345'}}}},'503':{'description':'Release configuration or verified artifact storage is unavailable.'}}
     if method=='get':
      responses['200']['content']={media:{'schema':{'type':'string','format':'binary'}}}
      responses['206']['content']={media:{'schema':{'type':'string','format':'binary'}}}
    elif path.endswith('/certifications/prepared') and method=='post':
     responses={'201':{'description':'Prepared certification study detail.','content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_StudyDetail'}}}},'401':{'description':'Authentication required.'},'404':{'description':'Note not found or caller not owner.'},'422':{'description':'Input validation failed.'}}
    elif path=='/notes' and method=='post':
     responses={'201':{'description':'Note created.','headers':{'ETag':{'schema':{'type':'string'},'description':'Current entity tag.'}},'content':{'application/json':{'schema':{'type':'object','additionalProperties':True}}}},'200':{'description':'Idempotent replay of existing note.','headers':{'ETag':{'schema':{'type':'string'},'description':'Current entity tag.'}},'content':{'application/json':{'schema':{'type':'object','additionalProperties':True}}}},'401':{'description':'Authentication required.'},'422':{'description':'Input validation failed.'},'503':{'description':'Storage service unavailable.'}}
    elif path=='/notes/{note_id}':
     if method=='get':
      responses={'200':{'description':'Current note content.','headers':{'ETag':{'schema':{'type':'string'},'description':'Current entity tag.'}},'content':{'application/json':{'schema':{'type':'object','additionalProperties':True}}}},'401':{'description':'Authentication required.'},'404':{'description':'Note not found.'},'503':{'description':'Storage service unavailable.'}}
     elif method in ('put','patch'):
      params.append({'name':'If-Match','in':'header','required':True,'schema':{'type':'string'},'description':'Required entity tag for optimistic concurrency.'})
      params.append({'name':'Idempotency-Key','in':'header','required':False,'schema':{'type':'string'},'description':'Optional client idempotency key.'})
      responses={'200':{'description':'Note updated.','headers':{'ETag':{'schema':{'type':'string'},'description':'Updated entity tag.'}},'content':{'application/json':{'schema':{'type':'object','additionalProperties':True}}}},'401':{'description':'Authentication required.'},'404':{'description':'Note not found.'},'409':{'description':'Revision conflict (If-Match revision mismatch).'},'428':{'description':'Precondition required (missing If-Match header).'},'422':{'description':'Validation failed.'},'503':{'description':'Storage service unavailable.'}}
     elif method=='delete':
      params.append({'name':'If-Match','in':'header','required':True,'schema':{'type':'string'},'description':'Required entity tag for optimistic concurrency.'})
      params.extend([{'name':'delete_owned_reports','in':'query','required':False,'schema':{'type':'string'},'description':'Set true to cascade deletion of owned reports.'},{'name':'confirm_reused_report_ids','in':'query','required':False,'schema':{'type':'string'},'description':'Comma-separated report IDs confirmed for deletion despite reuse.'}])
      responses={'204':{'description':'Note deleted without cascade.'},'200':{'description':'Note deleted with cascaded report deletion outcome.','content':{'application/json':{'schema':{'$ref':'#/components/schemas/AnnotationsDeleteNoteOutcome'}}}},'401':{'description':'Authentication required.'},'404':{'description':'Note not found.'},'409':{'description':'Conflict: revision conflict (If-Match mismatch) or report items reused by other notes without confirmation.'},'422':{'description':'Validation failed (malformed If-Match or parameters).'},'428':{'description':'Precondition required (missing If-Match header).'},'503':{'description':'Storage service unavailable.'}}
    elif path=='/notes/{note_id}/reports' and method=='post':
     responses={'201':{'description':'Report reference registered.','content':{'application/json':{'schema':{'type':'object','additionalProperties':True}}}},'401':{'description':'Authentication required.'},'404':{'description':'Note not found or caller not owner.'},'422':{'description':'Invalid input.'},'503':{'description':'Storage service unavailable.'}}
    elif path=='/notes/{note_id}/reports/delete-preview' and method=='get':
     responses={'200':{'description':'Preview of report items affected by note deletion.','content':{'application/json':{'schema':{'$ref':'#/components/schemas/AnnotationsReportDeletePreview'}}}},'401':{'description':'Authentication required.'},'404':{'description':'Note not found.'},'503':{'description':'Storage service unavailable.'}}
    elif path=='/notes/{note_id}/reports/retry-cleanup' and method=='post':
     responses={'200':{'description':'Cleanup retry outcome.','content':{'application/json':{'schema':{'type':'object','additionalProperties':True}}}},'401':{'description':'Authentication required.'},'404':{'description':'Note not found.'},'503':{'description':'Storage service unavailable.'}}
    elif path=='/notes/{note_id}/publication':
     if method=='get':
      responses={'200':{'description':'Current publication details.','headers':{'ETag':{'schema':{'type':'string'},'description':'Publication revision entity tag.'}},'content':{'application/json':{'schema':{'type':'object','additionalProperties':True}}}},'401':{'description':'Authentication required.'},'404':{'description':'Publication not found.'},'503':{'description':'Storage service unavailable.'}}
     elif method=='put':
      params.append({'name':'If-Match','in':'header','required':True,'schema':{'type':'string'},'description':'Required publication entity tag.'})
      responses={'200':{'description':'Publication updated.','headers':{'ETag':{'schema':{'type':'string'},'description':'Updated publication revision entity tag.'}},'content':{'application/json':{'schema':{'type':'object','additionalProperties':True}}}},'401':{'description':'Authentication required.'},'404':{'description':'Publication not found.'},'409':{'description':'Revision conflict (If-Match revision mismatch).'},'422':{'description':'Validation failed (malformed If-Match or parameters).'},'428':{'description':'Precondition required (missing If-Match header).'},'503':{'description':'Storage service unavailable.'}}
     elif method=='delete':
      params.append({'name':'If-Match','in':'header','required':True,'schema':{'type':'string'},'description':'Required publication entity tag.'})
      responses={'204':{'description':'Note unpublished.','headers':{'ETag':{'schema':{'type':'string'},'description':'Unpublished publication revision entity tag.'}}},'401':{'description':'Authentication required.'},'404':{'description':'Publication not found.'},'409':{'description':'Revision conflict (If-Match revision mismatch).'},'422':{'description':'Validation failed (malformed If-Match or parameters).'},'428':{'description':'Precondition required (missing If-Match header).'},'503':{'description':'Storage service unavailable.'}}
    else:
     responses={'200':{'description':'Current resource or operation result.','content':{'application/octet-stream' if binary else 'application/json':{'schema':{'type':'string','format':'binary'} if binary else {'type':'object','additionalProperties':True}}}},'404':{'description':'Resource missing, private, unpublished or expired.'},'422':{'description':'Input or registered document schema validation failed.'},'503':{'description':'A required storage or adapter service is unavailable.'}}
    if path=='/transcriptions/voice' and method=='post':
     cue={'type':'object','required':['start_ms','end_ms','text'],'properties':{'start_ms':{'type':'integer','minimum':0},'end_ms':{'type':'integer','minimum':1},'text':{'type':'string'}}}
     transcript={'type':'object','required':['text','segments'],'properties':{'text':{'type':'string'},'segments':{'type':'array','items':cue}}}
     message={'type':'object','required':['code','text'],'properties':{'code':{'type':'string'},'text':{'type':'string'}}}
     envelope={'type':'object','required':['message','data'],'properties':{'message':message,'data':transcript}}
     responses={'200':{'description':'Speech transcribed without creating an attachment.','content':{'application/json':{'schema':envelope}}},'401':{'description':'Authentication required.'},'413':{'description':'Audio exceeds the request limit.'},'415':{'description':'A WAV audio body is required.'},'422':{'description':'Audio could not be transcribed.'},'429':{'description':'Transcription is busy.'},'503':{'description':'Transcription service unavailable.'}}
    if path=='/transcriptions/{run_id}/feedback':responses.update({'413':{'description':'Request body exceeds 2,000,000 bytes.'},'429':{'description':'Per-account or per-network feedback rate or concurrency limit exceeded.'}})
    if '/instant/' in path:responses.update({'409':{'description':'Stale revision; reload before editing.'},'413':{'description':'50,000,000-byte per-file or aggregate active IP quota exceeded.'},'410':{'description':'Room expired 15 minutes after creation.'}})
    if path=='/instant/{code}/items/{id}' and method=='delete':
     params.append({'name':'If-Match','in':'header','required':True,'schema':{'type':'string'},'description':'Required expected positive item revision; accepts a decimal value with optional surrounding double quotes.'})
     responses.update({'422':{'description':'If-Match must be one positive item revision.'},'428':{'description':'Precondition required (missing If-Match header).'}})
    src_loc=(str(f.relative_to(a.workspace)) if f.is_relative_to(a.workspace) else ('annotations_api/'+str(f.relative_to(repo))))+':'+str(text[:match.start()].count('\n')+1)
    operation('annotations',path,method,method.upper()+' '+path,'Annotations v2 service. Public discovery lives under /public/*; root resource routes (/notes*, /projects*, /files*, /models*, /model_downloads*, /transcriptions*, /content_jobs*, /tasks*, /reports/destination, /instant/{code}/manager, /instant/{code}/visitors) require a signed-in session; /admin/* and /logs/stream require administrator access. Note mutations support study_links and transcription_run_id. Direct trusted LAN calls have no service authentication.',params,body,responses,src_loc)
 if ('/apps/annotations/v1/notes/{note_id}/certifications/prepared','post') not in seen:
  if '/apps/annotations/v1/notes/{note_id}/certifications/prepared' in previous.get('paths',{}):
   op=previous['paths']['/apps/annotations/v1/notes/{note_id}/certifications/prepared']['post']
   operations.setdefault('/apps/annotations/v1/notes/{note_id}/certifications/prepared',{})['post']=op
   seen.add(('/apps/annotations/v1/notes/{note_id}/certifications/prepared','post'))
   for name in ('AnnotationsPreparedCertificationInput','AnnotationsPreparedCertificationSourceInput','AnnotationsPreparedCertificationConfigInput'):
    if name in previous.get('components',{}).get('schemas',{}) and name not in components:
     components[name]=previous['components']['schemas'][name]

ACCEPTED_PRIOR_SCHEMAS={
 'Certifications_PrepareVisualJobInput':{
  'type':'object',
  'properties':{
   'template_id':{'type':'string'},
   'template_version':{'type':'integer'},
   'mapping':{'type':'object','additionalProperties':{'type':'array','items':{'type':'string'}}},
   'config':{'type':'object','additionalProperties':True},
   'rows':{'type':'array','items':{'type':'object','additionalProperties':True}},
   'width':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'height':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'scale':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'ttl_seconds':{'anyOf':[{'type':'integer'},{'type':'null'}]}
  },
  'required':['template_id','template_version','mapping','config','rows']
 },
 'Certifications_RenderJobDescriptor':{
  'type':'object',
  'properties':{
   'job_id':{'type':'string'},
   'template_id':{'type':'string'},
   'template_version':{'type':'integer'},
   'mapping':{'type':'object','additionalProperties':{'type':'array','items':{'type':'string'}}},
   'config':{'type':'object','additionalProperties':True},
   'rows':{'type':'array','items':{'type':'object','additionalProperties':True}},
   'width':{'type':'integer'},
   'height':{'type':'integer'},
   'scale':{'type':'integer'},
   'expires_at':{'type':'integer'}
  },
  'required':['job_id','template_id','template_version','mapping','config','rows','width','height','scale','expires_at']
 },
 'Certifications_PreparedVisualJobResult':{
  'type':'object',
  'properties':{
   'question_id':{'type':'string'},
   'question_version_id':{'type':'string'},
   'render_job':{'$ref':'#/components/schemas/Certifications_RenderJobDescriptor'}
  },
  'required':['question_id','question_version_id','render_job']
 },
 'Certifications_UploadVisualInput':{
  'type':'object',
  'properties':{
   'question_version_id':{'type':'string'},
   'render_job_id':{'type':'string'},
   'expected_width':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'expected_height':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'expected_scale':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'png_base64':{'type':'string'}
  },
  'required':['question_version_id','render_job_id','png_base64']
 },
 'Certifications_QuestionVisual':{
  'type':'object',
  'properties':{
   'id':{'type':'string'},
   'mime_type':{'type':'string'},
   'created_at':{'type':'integer'}
  },
  'required':['id','mime_type','created_at']
 },
 'Certifications_UploadVisualReceipt':{
  'type':'object',
  'properties':{
   'id':{'type':'string'},
   'mime_type':{'type':'string'},
   'created_at':{'type':'integer'},
   'prepared_question_version_id':{'type':'string'},
   'result_question_version_id':{'type':'string'},
   'result_quiz_version_id':{'type':'string'}
  },
  'required':['id','mime_type','created_at','prepared_question_version_id','result_question_version_id','result_quiz_version_id']
 },
 'Certifications_AttemptVisualReference':{
  'type':'object',
  'properties':{
   'id':{'type':'string'},
   'mime_type':{'type':'string'},
   'created_at':{'type':'integer'}
  },
  'required':['id','mime_type','created_at']
 },
 'Certifications_TakingQuestion':{
  'type':'object',
  'properties':{
   'alternatives':{},
   'language':{'type':'string'},
   'origin':{'type':'string'},
   'prompt':{'type':'string'},
   'question_id':{'type':'string'},
   'question_version_id':{'type':'string'},
   'selected_option_id':{'anyOf':[{'type':'string'},{'type':'null'}]},
   'visuals':{'type':'array','items':{'$ref':'#/components/schemas/Certifications_AttemptVisualReference'}}
  },
  'required':['alternatives','language','origin','prompt','question_id','question_version_id','visuals']
 },
 'Certifications_ReviewedQuestion':{
  'type':'object',
  'properties':{
   'alternatives':{},
   'citation_ref':{'type':'string'},
   'correct_id':{'type':'string'},
   'explanation':{'type':'string'},
   'is_correct':{'type':'boolean'},
   'language':{'type':'string'},
   'origin':{'type':'string'},
   'prompt':{'type':'string'},
   'question_id':{'type':'string'},
   'question_version_id':{'type':'string'},
   'selected_option_id':{'anyOf':[{'type':'string'},{'type':'null'}]},
   'visuals':{'type':'array','items':{'$ref':'#/components/schemas/Certifications_AttemptVisualReference'}}
  },
  'required':['alternatives','citation_ref','correct_id','explanation','is_correct','language','origin','prompt','question_id','question_version_id','visuals']
 },
 'Certifications_VisualRenderBody':{
  'type':'object',
  'properties':{
   'visual_spec':{'type':'object','additionalProperties':True}
  },
  'required':['visual_spec']
 },
 'Certifications_CreateStudyInput':{
  'type':'object',
  'properties':{
   'title':{'type':'string'},
   'description':{'type':'string'}
  },
  'required':['title']
 },
 'Certifications_ScoreBandCount':{
  'type':'object',
  'properties':{
   'band':{'type':'string'},
   'count':{'type':'integer'},
   'percentage':{'type':'number'}
  },
  'required':['band','count','percentage']
 },
 'Certifications_QuestionProvenanceStats':{
  'type':'object',
  'properties':{
   'total_questions':{'type':'integer'},
   'generated_with_cortex_count':{'type':'integer'},
   'supplied_by_creator_count':{'type':'integer'}
  },
  'required':['total_questions','generated_with_cortex_count','supplied_by_creator_count']
 },
 'Certifications_AttemptHistoryItem':{
  'type':'object',
  'properties':{
   'id':{'type':'string'},
   'quiz_id':{'type':'string'},
   'quiz_version_id':{'type':'string'},
   'status':{'type':'string'},
   'score_correct':{'type':'integer'},
   'score_total':{'type':'integer'},
   'started_at':{'type':'integer'},
   'completed_at':{'anyOf':[{'type':'integer'},{'type':'null'}]}
  },
  'required':['id','quiz_id','quiz_version_id','status','score_correct','score_total','started_at']
 },
 'Certifications_PublicQuizStats':{
  'type':'object',
  'properties':{
   'quiz_id':{'type':'string'},
   'completed_attempt_count':{'type':'integer'},
   'distinct_participants':{'type':'integer'},
   'basis':{'type':'string'},
   'average_score_pct':{'anyOf':[{'type':'number'},{'type':'null'}]},
   'typical_duration_sec':{'anyOf':[{'type':'integer'},{'type':'null'}]}
  },
  'required':['quiz_id','completed_attempt_count','distinct_participants','basis']
 },
 'Certifications_QuotaMeter':{
  'type':'object',
  'properties':{
   'used_bytes':{'type':'integer'},
   'reserved_bytes':{'type':'integer'},
   'max_file_bytes':{'type':'integer'},
   'max_study_bytes':{'type':'integer'},
   'max_account_bytes':{'type':'integer'},
   'remaining_account_bytes':{'type':'integer'}
  },
  'required':['used_bytes','reserved_bytes','max_file_bytes','max_study_bytes','max_account_bytes','remaining_account_bytes']
 },
 'Certifications_SourceSummary':{
  'type':'object',
  'properties':{
   'id':{'type':'string'},
   'filename':{'type':'string'},
   'mime_type':{'type':'string'},
   'size_bytes':{'type':'integer'},
   'sha256':{'type':'string'},
   'fsm_ref':{'type':'string'},
   'source_kind':{'type':'string'},
   'status':{'type':'string'},
   'selection_kind':{'type':'string'},
   'selection_spec':{'type':'string'},
   'is_restricted':{'type':'boolean'},
   'external_ref':{'type':'string'},
   'created_at':{'type':'integer'},
   'updated_at':{'type':'integer'}
  },
  'required':['id','filename','mime_type','size_bytes','sha256','fsm_ref','source_kind','status','selection_kind','selection_spec','is_restricted','external_ref','created_at','updated_at']
 },
 'Certifications_StudySummary':{
  'type':'object',
  'properties':{
   'id':{'type':'string'},
   'title':{'type':'string'},
   'description':{'type':'string'},
   'source_origin':{'type':'string'},
   'status':{'type':'string'},
   'quiz_id':{'type':'string'},
   'expires_at':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'created_at':{'type':'integer'},
   'updated_at':{'type':'integer'}
  },
  'required':['id','title','description','source_origin','status','quiz_id','created_at','updated_at']
 }
}

def rust_certifications(repo):
 if not (repo/'lib/presentation/mod.rs').exists():return
 import copy
 before=copy.deepcopy(components)
 rust_models(repo,'lib')
 selected_names=[
  'PreparedSourceRef','PreparedStudyInput','PreparedStudyConfig','CreateStudyInput','UpdateStudyInput',
  'SelectionInput','StudySummary','SourceSummary','QuotaMeter','StudyDetail',
  'AnalysisSummary','EstimateResponse','StartGenerationInput','GenerationJobSummary',
  'QuestionAlternative','QuestionVisual','AuthorQuestion','CreateQuestionInput',
  'UpdateQuestionInput','CsvImportBody','CsvImportResult','VisualRenderBody',
  'TagInfo','CatalogQuizSummary','CatalogPage','PublicQuestionPreview','PublicQuizDetail',
  'PublicQuizStats','PublishBody','TakingQuestion','AttemptView','AnswerBody',
  'ActivityEventInput','EventsBody','AttemptHistoryItem','StatsGroup','ThreeGroupStats',
  'ActivityEventRecord','ActivitySummary','ReviewedQuestion','AttemptResults',
  'HolderIdentity','IdentityBody','CertificateRecord','CertificatePage','PublicCertificateVerification',
  'RuntimeSettingItem','UpdateSettingInput','SettingsPatchBody','OriginOverrideBody',
  'HolderUpdateBody','RevokeBody','AdminStatistics','SchemaDraftBody','SchemaStatusBody',
  'AvailableStudyTag','StudyHistoryPage','OwnerQuizSummary','AttemptHistoryPage',
  'CsvValidRow','CsvInvalidRow','PublicSourceMaterial','QuestionProvenanceStats','ScoreBandCount',
  'PrepareVisualJobInput','PreparedVisualJobResult','RenderJobDescriptor','UploadVisualInput',
  'UploadVisualReceipt','AttemptVisualReference',
  'UploadSourceBody','StudyQuizLifecycle','QuizLifecycle','VersionDecision','RevealAnswerInput',
  'AuthorQuestionPreview','ReuseQuestionsInput','ReuseQuestionsResult'
 ]
 selected={k:copy.deepcopy(components[k]) for k in selected_names if k in components}
 def get_refs(val):
  if isinstance(val,dict):
   ref=val.get('$ref','')
   if ref.startswith('#/components/schemas/'):yield ref.rsplit('/',1)[-1]
   for v in val.values():yield from get_refs(v)
  elif isinstance(val,list):
   for item in val:yield from get_refs(item)
 queue=list(selected.keys())
 while queue:
  model_name=queue.pop()
  for ref_name in get_refs(selected[model_name]):
   if ref_name not in selected and ref_name in components:
    selected[ref_name]=copy.deepcopy(components[ref_name]);queue.append(ref_name)
 # Certifications uses an ordinary flattened struct for owner capabilities.
 # Keep this adjustment local; do not change other applications' discovery.
 if 'StudySummary' in selected and 'StudyQuizLifecycle' in selected:
  summary=selected['StudySummary'];capabilities=selected['StudyQuizLifecycle']
  summary.setdefault('properties',{}).pop('lifecycle',None)
  summary['properties'].update(copy.deepcopy(capabilities.get('properties',{})))
  summary['required']=[key for key in summary.get('required',[]) if key!='lifecycle']+capabilities.get('required',[])
 for name in ('QuizLifecycle','StudyQuizLifecycle','StudySummary'):
  if name in selected:
   selected[name].setdefault('properties',{})['quiz_version_id']={'type':['string','null']}
   selected[name]['required']=list(dict.fromkeys(selected[name].get('required',[])+['quiz_version_id']))
   selected[name]['properties']['quiz_lifecycle']={'type':'string','enum':['draft','active','legacy_unclassified']}
 for name in ('AuthorQuestionPreview','PublicQuestionPreview'):
  if name in selected:
   selected[name]['additionalProperties']=False
   selected[name].setdefault('properties',{})['alternatives']={'type':'array','items':{'oneOf':[{'type':'string'},{'type':'object','additionalProperties':False,'properties':{'id':{'type':'string'},'text':{'type':'string'}},'required':['id','text']}]}}
 if 'VersionDecision' in selected:
  selected['VersionDecision']={'type':'object','additionalProperties':False,'properties':{'expected_quiz_version_id':{'type':['string','null']}},'required':['expected_quiz_version_id']}
 if 'RevealAnswerInput' in selected:
  selected['RevealAnswerInput']['properties']['acknowledge_practice_only']={'type':'boolean','const':True}
 components.clear();components.update(before)
 def namespace(value):
  if isinstance(value,dict):
   return {k:('#/components/schemas/Certifications_'+v.rsplit('/',1)[-1] if k=='$ref' and v.rsplit('/',1)[-1] in selected else namespace(v)) for k,v in value.items()}
  if isinstance(value,list):return [namespace(x) for x in value]
  return value
 for name,model in selected.items():
  cname='Certifications_'+name
  components[cname]=namespace(model)
 if 'Certifications_QuestionVisual' in components:
  components['Certifications_QuestionVisual']['properties'].pop('fsm_ref',None)
  if 'required' in components['Certifications_QuestionVisual'] and 'fsm_ref' in components['Certifications_QuestionVisual']['required']:
   components['Certifications_QuestionVisual']['required'].remove('fsm_ref')
 components['Certifications_AppReleaseMetadata']={
  'type':'object','additionalProperties':False,
  'properties':{
   'version':{'type':'string'},'build_number':{'type':'integer'},
   'sha256':{'type':'string','pattern':'^[0-9a-f]{64}$'},
   'size_bytes':{'type':'integer'},'download_url':{'type':'string'},'filename':{'type':'string'}
  },'required':['version','build_number','sha256','size_bytes','download_url','filename']
 }
 components['Certifications_RegisterReleaseInput']={
  'type':'object','additionalProperties':False,
  'properties':{
   'version':{'type':'string'},'build_number':{'type':'integer'},
   'sha256':{'type':'string'},'size_bytes':{'type':'integer'},'fsm_ref':{'type':'string'}
  },'required':['version','build_number','sha256','size_bytes','fsm_ref']
 }
 components['Certifications_ReleaseReceipt']={
  'type':'object','properties':{
   'id':{'type':'string'},'active':{'type':'boolean'},
   'metadata':{'$ref':'#/components/schemas/Certifications_AppReleaseMetadata'}
  },'required':['id','active','metadata']
 }
 components['Certifications_UploadSourceBody']={
  'type':'object',
  'properties':{
   'kind':{'type':'string','description':'Source reference kind. Values "fsm_ref", "link", or "report" select the reference source branch; omitted or other values fall back to direct text source creation requiring content_text.'},
   'filename':{'type':'string','description':'Display filename for the source.'},
   'mime_type':{'type':'string','default':'text/plain','description':'MIME type of the source material.'},
   'content_text':{'type':'string','description':'Raw text content for direct text source uploads. Required when kind does not select a reference branch.'},
   'external_ref':{'type':'string','description':'External reference URI or identifier.'},
   'fsm_ref':{'type':'string','description':'Storage artifact reference authorized by backend. Not accepted when kind is "report", where backend derives lineage and restrictions.'},
   'size_bytes':{'type':'integer','description':'Declared size in bytes for referenced source.'},
   'is_restricted':{'type':'boolean','default':False,'description':'Source restriction flag. For report references, restrictions and access controls are enforced and derived by the backend and cannot be cleared by caller.'}
  },
  'required':['filename'],
  'additionalProperties':False
 }
 components['Certifications_PreparedStudyConfig']={
  'type':'object',
  'properties':{
   'language':{'type':'string','default':'en'},
   'count':{'type':'integer','default':10,'minimum':1,'maximum':20}
  },
  'additionalProperties':False
 }
 components.setdefault('Certifications_PreparedStudyInput',{'type':'object','properties':{}})
 components['Certifications_PreparedStudyInput'].setdefault('properties',{})
 components['Certifications_PreparedStudyInput']['properties']['config']={
  'anyOf':[{'$ref':'#/components/schemas/Certifications_PreparedStudyConfig'},{'type':'null'}]
 }
 components.setdefault('Certifications_StudyDetail',{'type':'object','properties':{}})
 components['Certifications_StudyDetail'].setdefault('properties',{})
 components['Certifications_StudyDetail']['properties'].setdefault('study',{'$ref':'#/components/schemas/Certifications_StudySummary'})
 components['Certifications_StudyDetail']['properties'].setdefault('sources',{'type':'array','items':{'$ref':'#/components/schemas/Certifications_SourceSummary'}})
 components['Certifications_StudyDetail']['properties'].setdefault('quota',{'$ref':'#/components/schemas/Certifications_QuotaMeter'})
 components['Certifications_StudyDetail']['properties']['config']={
  'anyOf':[{'$ref':'#/components/schemas/Certifications_PreparedStudyConfig'},{'type':'null'}]
 }
 components['Certifications_AvailableStudyTag']={
  'type':'object',
  'properties':{
   'slug':{'type':'string'},
   'label':{'type':'string'}
  },
  'required':['slug','label']
 }
 components['Certifications_StudyHistoryPage']={
  'type':'object',
  'properties':{
   'items':{'type':'array','items':{'$ref':'#/components/schemas/Certifications_StudySummary'}},
   'total':{'type':'integer'},
   'limit':{'type':'integer'},
   'offset':{'type':'integer'},
   'available_tags':{'type':'array','items':{'$ref':'#/components/schemas/Certifications_AvailableStudyTag'}}
  },
  'required':['items','total','limit','offset','available_tags']
 }
 components['Certifications_OwnerQuizSummary']={
  'type':'object',
  'properties':{
   'quiz_id':{'type':'string'},
   'active_version_id':{'anyOf':[{'type':'string'},{'type':'null'}]},
   'title':{'anyOf':[{'type':'string'},{'type':'null'}]},
   'question_count':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'subject':{'anyOf':[{'type':'string'},{'type':'null'}]}
  },
  'required':['quiz_id']
 }
 components['Certifications_AttemptHistoryPage']={
  'type':'object',
  'properties':{
   'items':{'type':'array','items':{'$ref':'#/components/schemas/Certifications_AttemptHistoryItem'}},
   'total':{'type':'integer'},
   'limit':{'type':'integer'},
   'offset':{'type':'integer'}
  },
  'required':['items','total','limit','offset']
 }
 components['Certifications_PrepareVisualJobInput']={
  'type':'object',
  'properties':{
   'template_id':{'type':'string'},
   'template_version':{'type':'integer'},
   'mapping':{'type':'object','additionalProperties':{'type':'array','items':{'type':'string'}}},
   'config':{'type':'object','additionalProperties':True},
   'rows':{'type':'array','items':{'type':'object','additionalProperties':True}},
   'width':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'height':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'scale':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'ttl_seconds':{'anyOf':[{'type':'integer'},{'type':'null'}]}
  },
  'required':['template_id','template_version','mapping','config','rows']
 }
 authoring_file=repo/'lib/domain/authoring.rs'
 authoring_source=authoring_file.read_text() if authoring_file.exists() else ''
 user_visual_source=re.search(r'pub struct PrepareVisualJobInput\s*\{([^}]+)\}',authoring_source,re.S)
 if user_visual_source and re.search(r'pub source\s*:',user_visual_source[1]):
  components['Certifications_ReportRenderSource']={
   'type':'object','additionalProperties':False,
   'properties':{
    'project':{'type':'string'},'report':{'type':'string'},'dataset':{'type':'string'},
    'filters':{'type':'object','additionalProperties':{'type':'string'},'description':'Complete f.<field> filter query keys.'},
    'lang':{'anyOf':[{'type':'string','enum':['en','pt-BR','th']},{'type':'null'}]}
   },'required':['project','report','dataset']
  }
  prepare=components['Certifications_PrepareVisualJobInput']
  prepare['additionalProperties']=False
  prepare['properties'].pop('rows',None)
  prepare['properties']['source']={'$ref':'#/components/schemas/Certifications_ReportRenderSource'}
  prepare['required']=[key for key in prepare['required'] if key!='rows']+['source']
 components['Certifications_RenderJobDescriptor']={
  'type':'object',
  'properties':{
   'job_id':{'type':'string'},
   'template_id':{'type':'string'},
   'template_version':{'type':'integer'},
   'mapping':{'type':'object','additionalProperties':{'type':'array','items':{'type':'string'}}},
   'config':{'type':'object','additionalProperties':True},
   'rows':{'type':'array','items':{'type':'object','additionalProperties':True}},
   'width':{'type':'integer'},
   'height':{'type':'integer'},
   'scale':{'type':'integer'},
   'expires_at':{'type':'integer'}
  },
  'required':['job_id','template_id','template_version','mapping','config','rows','width','height','scale','expires_at']
 }
 components['Certifications_PreparedVisualJobResult']={
  'type':'object',
  'properties':{
   'question_id':{'type':'string'},
   'question_version_id':{'type':'string'},
   'render_job':{'$ref':'#/components/schemas/Certifications_RenderJobDescriptor'}
  },
  'required':['question_id','question_version_id','render_job']
 }
 components['Certifications_UploadVisualInput']={
  'type':'object',
  'properties':{
   'question_version_id':{'type':'string'},
   'render_job_id':{'type':'string'},
   'expected_width':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'expected_height':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'expected_scale':{'anyOf':[{'type':'integer'},{'type':'null'}]},
   'png_base64':{'type':'string'}
  },
  'required':['question_version_id','render_job_id','png_base64']
 }
 components['Certifications_QuestionVisual']={
  'type':'object',
  'properties':{
   'id':{'type':'string'},
   'mime_type':{'type':'string'},
   'created_at':{'type':'integer'}
  },
  'required':['id','mime_type','created_at']
 }
 components['Certifications_UploadVisualReceipt']={
  'type':'object',
  'properties':{
   'id':{'type':'string'},
   'mime_type':{'type':'string'},
   'created_at':{'type':'integer'},
   'prepared_question_version_id':{'type':'string'},
   'result_question_version_id':{'type':'string'},
   'result_quiz_version_id':{'type':'string'}
  },
  'required':['id','mime_type','created_at','prepared_question_version_id','result_question_version_id','result_quiz_version_id']
 }
 components['Certifications_AttemptVisualReference']={
  'type':'object',
  'properties':{
   'id':{'type':'string'},
   'mime_type':{'type':'string'},
   'created_at':{'type':'integer'}
  },
  'required':['id','mime_type','created_at']
 }
 if 'Certifications_TakingQuestion' in components:
  components['Certifications_TakingQuestion']['properties']['visuals']={
   'type':'array',
   'items':{'$ref':'#/components/schemas/Certifications_AttemptVisualReference'}
  }
  if 'visuals' not in components['Certifications_TakingQuestion'].get('required',[]):
   components['Certifications_TakingQuestion'].setdefault('required',[]).append('visuals')
 if 'Certifications_ReviewedQuestion' in components:
  components['Certifications_ReviewedQuestion']['properties']['visuals']={
   'type':'array',
   'items':{'$ref':'#/components/schemas/Certifications_AttemptVisualReference'}
  }
  if 'visuals' not in components['Certifications_ReviewedQuestion'].get('required',[]):
   components['Certifications_ReviewedQuestion'].setdefault('required',[]).append('visuals')
 if 'Certifications_PublicQuizStats' in components:
  components['Certifications_PublicQuizStats']['properties']['score_distribution_report_view']={
   'type':'object',
   'properties':{
    'descriptor':{
     'type':'object',
     'properties':{
      'dataset_id':{'type':'string'},
      'title':{'type':'string'},
      'description':{'type':'string'},
      'equation':{'type':['string','null']},
      'fields':{'type':'array','items':{'type':'object','additionalProperties':True}},
      'filters':{'type':'array','items':{'type':'object','additionalProperties':True}},
      'data_tier':{'type':'string'},
      'can_view':{'type':'boolean'},
      'visibility':{'type':'string','enum':['public','restricted']},
      'meta':{'type':'object','additionalProperties':True}
     },
     'required':['dataset_id','title','fields','data_tier','can_view','visibility']
    },
    'rows':{'type':'array','items':{'type':'object','additionalProperties':True}},
    'offset':{'type':'integer'},
    'limit':{'type':'integer'},
    'total_rows':{'type':'integer'},
    'visual':{'type':'object','additionalProperties':True},
    'template_definition':{'type':'object','additionalProperties':True}
   }
  }
 reports_file=repo/'lib/dal/reports.rs'
 reports_source=reports_file.read_text() if reports_file.exists() else ''
 render_descriptor=re.search(r'pub struct RenderJobDescriptor\s*\{([^}]+)\}',reports_source,re.S)
 if render_descriptor and re.search(r'pub fields\s*:',render_descriptor[1]):
  components['Certifications_RenderJobDescriptor']['properties']['fields']={'type':'array','items':{'$ref':'#/components/schemas/FieldInfo'}}
  if 'fields' not in components['Certifications_RenderJobDescriptor']['required']:components['Certifications_RenderJobDescriptor']['required'].append('fields')
 desc='Certifications v2 service. Public routes serve catalog quizzes, reusable questions and certificate verification; /studies/*, /generations/*, /attempts/* and /me/* require a signed-in session; /admin/* and /logs/stream require administrator access.'
 base_desc=desc
 for f in sorted((repo/'lib/presentation').glob('*.rs')):
  text=f.read_text()
  for match in re.finditer(r'\.route\(\s*"([^"]+)"\s*,',text):
   path=match[1];i=match.end();start=i;depth=1
   while i<len(text) and depth:
    if text[i]=='(':depth+=1
    elif text[i]==')':depth-=1
    i+=1
   expr=text[start:i-1]
   for method in re.findall(r'\b(get|head|post|put|patch|delete)\(',expr):
    desc=base_desc
    params=[];body=None;responses={}
    for p_match in re.finditer(r'\{(\w+)\}',path):
     params.append({'name':p_match.group(1),'in':'path','required':True,'schema':{'type':'string'}})
    if path=='/downloads/{platform}' and method=='get':
     release_responses={
      '200':{'description':'Current approved release metadata. No internal storage reference or credential is exposed.','content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_AppReleaseMetadata'}}}},
      '404':{'description':'No active release exists for this platform.'}
     }
     for platform in ('android','linux-x64'):
      concrete='/downloads/'+platform
      operation('certifications',concrete,method,'Read '+platform+' release metadata',
       'Only these two platform paths are public. The returned download_url uses the gateway API; package bytes remain in private release storage behind the backend.',[],None,release_responses,str(f.relative_to(a.workspace))+':'+str(text[:match.start()].count('\n')+1))
     continue
    if path in ('/downloads/android/apk','/downloads/linux-x64/tar.gz') and method in ('get','head'):
     mime='application/vnd.android.package-archive' if path.endswith('/apk') else 'application/gzip'
     release_responses={
      '200':{'description':'Approved package bytes.' if method=='get' else 'Package headers without a response body.',
       'headers':{'Content-Length':{'schema':{'type':'integer'}},'Content-Disposition':{'schema':{'type':'string'}},'ETag':{'schema':{'type':'string'},'description':'Quoted SHA-256 digest.'}}},
      '404':{'description':'No active release exists.'},'503':{'description':'Release content is unavailable or fails integrity verification.'}
     }
     if method=='get':release_responses['200']['content']={mime:{'schema':{'type':'string','format':'binary'}}}
     operation('certifications',path,method,'Download approved '+('Android APK' if path.endswith('/apk') else 'Linux x64 archive'),
      'Public read-only API proxy. GET streams verified package bytes; HEAD has no body. Package metadata and activation are managed separately by an administrator.',[],None,release_responses,str(f.relative_to(a.workspace))+':'+str(text[:match.start()].count('\n')+1))
     continue
    if path.startswith('/admin/downloads/') and method=='post':
     release_body=None
     if path=='/admin/downloads/{platform}':
      release_body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_RegisterReleaseInput'}}}}
     operation('certifications',path,method,'Stage app release' if release_body else 'Activate verified app release',
      'Administrator-only release management. Registration verifies the referenced package and leaves it inactive. Activation rechecks integrity before changing the active pointer.',params,release_body,
      {('201' if release_body else '200'):{'description':'Verified release receipt.','content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_ReleaseReceipt'}}}}},str(f.relative_to(a.workspace))+':'+str(text[:match.start()].count('\n')+1))
     continue
    if path=='/studies' and method=='get':
     params.extend([
      {'name':'limit','in':'query','schema':{'type':'integer'}},
      {'name':'offset','in':'query','schema':{'type':'integer'}},
      {'name':'q','in':'query','schema':{'type':'string'}},
      {'name':'created_from','in':'query','schema':{'type':'integer'}},
      {'name':'created_to','in':'query','schema':{'type':'integer'}},
      {'name':'status','in':'query','schema':{'type':'string'}},
      {'name':'quiz_id','in':'query','schema':{'type':'string'}},
      {'name':'tag','in':'query','schema':{'type':'string'}}
     ])
    elif path=='/reports/picker':
     params.extend([{'name':'q','in':'query','schema':{'type':'string'}},{'name':'limit','in':'query','schema':{'type':'integer'}}])
    elif path=='/studies/{study_id}/estimate':
     params.extend([{'name':'language','in':'query','schema':{'type':'string'}},{'name':'count','in':'query','schema':{'type':'integer'}}])
    elif path=='/generations/{job_id}/events':
     params.append({'name':'after','in':'query','schema':{'type':'integer'}})
    elif path=='/catalog' and method=='get':
     params.extend([{'name':'q','in':'query','schema':{'type':'string'}},{'name':'language','in':'query','schema':{'type':'string'}},{'name':'tag','in':'query','schema':{'type':'string'}},{'name':'origin','in':'query','schema':{'type':'string'}},{'name':'suggest','in':'query','schema':{'type':'boolean'}},{'name':'limit','in':'query','schema':{'type':'integer'}},{'name':'offset','in':'query','schema':{'type':'integer'}}])
    elif path=='/studies/{study_id}/questions' and method=='get':
     params.append({'name':'view','in':'query','schema':{'type':'string','enum':['preview']},'description':'Use preview for answer-neutral composition. Omitted view is legacy full-key access requiring prior explicit advance knowledge.'})
    elif path=='/catalog/questions':
     params.extend([{'name':'q','in':'query','schema':{'type':'string'}},{'name':'language','in':'query','schema':{'type':'string'}},{'name':'origin','in':'query','schema':{'type':'string'}},{'name':'limit','in':'query','schema':{'type':'integer'}}])
    elif path=='/attempts' and method=='get':
     params.extend([
      {'name':'limit','in':'query','schema':{'type':'integer'}},
      {'name':'offset','in':'query','schema':{'type':'integer'}},
      {'name':'q','in':'query','schema':{'type':'string'}},
      {'name':'started_from','in':'query','schema':{'type':'integer'}},
      {'name':'started_to','in':'query','schema':{'type':'integer'}},
      {'name':'quiz_id','in':'query','schema':{'type':'string'}},
      {'name':'tag','in':'query','schema':{'type':'string'}},
      {'name':'status','in':'query','schema':{'type':'string'}}
     ])
    elif path=='/admin/cleanup' and method=='get':
     params.extend([{'name':k,'in':'query','schema':{'type':'integer'}} for k in ('limit','offset')])
    elif path=='/studies/{study_id}/sources/{source_id}/content':
     params.append({'name':'Range','in':'header','schema':{'type':'string'}})
    if path=='/studies' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_CreateStudyInput'}}}}
    elif path=='/studies/prepared' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_PreparedStudyInput'}}}}
    elif path=='/studies/{study_id}' and method=='patch':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_UpdateStudyInput'}}}}
    elif path=='/studies/{study_id}/sources' and method=='post':
     body={
      'required':True,
      'content':{
       'multipart/form-data':{
        'schema':{
         'type':'object',
         'required':['file'],
         'properties':{
          'file':{'type':'string','format':'binary','description':'Binary source file payload'},
          'filename':{'type':'string','description':'Optional bounded filename override'},
          'mime_type':{'type':'string','description':'Optional bounded MIME type override'}
         },
         'additionalProperties':False
        }
       },
       'application/json':{
        'schema':{'$ref':'#/components/schemas/Certifications_UploadSourceBody'}
       }
      }
     }
    elif path=='/studies/{study_id}/sources/{source_id}/selection' and method=='patch':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_SelectionInput'}}}}
    elif path=='/studies/{study_id}/generations' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_StartGenerationInput'}}}}
    elif path=='/studies/{study_id}/questions' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_CreateQuestionInput'}}}}
    elif path in ('/studies/{study_id}/draft-adoption','/studies/{study_id}/finalization') and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_VersionDecision'}}}}
    elif path=='/studies/{study_id}/questions/{question_id}/answer-reveal' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_RevealAnswerInput'}}}}
    elif path=='/studies/{study_id}/questions/reuse' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_ReuseQuestionsInput'}}}}
    elif path=='/studies/{study_id}/questions/import' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_CsvImportBody'}}}}
    elif path=='/studies/{study_id}/questions/{question_id}' and method=='patch':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_UpdateQuestionInput'}}}}
    elif path=='/studies/{study_id}/questions/{question_id}/visual_jobs' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_PrepareVisualJobInput'}}}}
    elif path=='/studies/{study_id}/questions/{question_id}/visuals' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_UploadVisualInput'}}}}
    elif path=='/studies/{study_id}/publication' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_PublishBody'}}}}
    elif path=='/me/identity' and method=='put':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_IdentityBody'}}}}
    elif path=='/attempts/{attempt_id}/answers/{question_id}' and method=='put':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_AnswerBody'}}}}
    elif path=='/attempts/{attempt_id}/events' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_EventsBody'}}}}
    elif path=='/admin/settings' and method=='patch':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_SettingsPatchBody'}}}}
    elif path=='/admin/schemas/{schema_name}/versions' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_SchemaDraftBody'}}}}
    elif path=='/admin/schemas/{schema_name}/versions/{version}' and method=='patch':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_SchemaDraftBody'}}}}
    elif path=='/admin/schemas/{schema_name}/versions/{version}/status' and method=='patch':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_SchemaStatusBody'}}}}
    elif path=='/admin/quizzes/{quiz_id}/origin' and method=='patch':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_OriginOverrideBody'}}}}
    elif path=='/admin/holders/{holder_id}' and method=='patch':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_HolderUpdateBody'}}}}
    elif path=='/admin/certificates/{certificate_code}/revocation' and method=='post':
     body={'required':True,'content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_RevokeBody'}}}}
    sse=method=='get' and (path=='/logs/stream' or path.endswith('/events'))
    if sse:
     responses={'200':{'description':'Server-sent events stream.','content':{'text/event-stream':{'schema':{'type':'string'},'example':'event: log\ndata: ready\n\n'}}}}
    elif path=='/certificates/{certificate_code}/files/{format}':
     responses={'200':{'description':'Rendered certificate file (PDF or SVG).','content':{'application/pdf':{'schema':{'type':'string','format':'binary'}},'image/svg+xml':{'schema':{'type':'string'}}}},'404':{'description':'Certificate not found or format unsupported.'}}
    elif path=='/studies/{study_id}/sources/{source_id}/content':
     responses={'200':{'description':'Full source artifact stream.', 'content':{'application/octet-stream':{'schema':{'type':'string','format':'binary'}}}},'206':{'description':'Partial range source artifact stream.'},'416':{'description':'Requested byte range not satisfiable.'},'404':{'description':'Source not found.'}}
    elif path=='/studies/{study_id}/questions/{question_id}/visual_jobs' and method=='post':
     responses={'201':{'description':'Prepared visual render job descriptor.','content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_PreparedVisualJobResult'}}}},'401':{'description':'Authentication required.'},'403':{'description':'require_owner: caller does not own this study or question.'},'404':{'description':'Study or question not found.'},'409':{'description':'quiz_already_published or reused_question_immutable.'},'410':{'description':'study_expired: elapsed draft or expired study.'},'422':{'description':'invalid_dimensions, scale, or ttl.'},'503':{'description':'Reports service unavailable or render job preparation failed.'}}
    elif path=='/studies/{study_id}/questions/{question_id}/visuals' and method=='post':
     responses={'201':{'description':'Uploaded question visual receipt. Durable identical replay succeeds prior to job expiry lookup.','content':{'application/json':{'schema':{'$ref':'#/components/schemas/Certifications_UploadVisualReceipt'}}}},'400':{'description':'visual_insert_failed: insertion/persistence failure after compensation attempt and no matching winner.'},'401':{'description':'Authentication required.'},'403':{'description':'Caller does not own this study or prepared render job owner mismatch.'},'404':{'description':'Study, question or prepared job not found.'},'409':{'description':'Study/question version mismatch, reused question conflict, or concurrent publication/hash conflict.'},'410':{'description':'study_expired: elapsed draft or expired study.'},'422':{'description':'render_job_expired or payload validation failed.'},'503':{'description':'Database, storage or Reports service unavailable.'}}
    elif path=='/studies/{study_id}/questions/{question_id}/visuals/{visual_id}' and method=='get':
     responses={'200':{'description':'Rendered question visual PNG bytes. Response is private to the study owner with Cache-Control: no-store enforced by shared backend presentation middleware.','headers':{'Cache-Control':{'description':'Strict no-store cache control enforced by shared presentation middleware.','schema':{'type':'string','example':'no-store'}}},'content':{'image/png':{'schema':{'type':'string','format':'binary'}}}},'403':{'description':'Caller does not own this study question or visual.'},'404':{'description':'Visual not found.'},'503':{'description':'Visual store unavailable.'}}
    elif path=='/attempts/{attempt_id}/question_versions/{question_version_id}/visuals/{visual_id}' and method=='get':
     responses={'200':{'description':'Pinned attempt question visual PNG bytes. Response is private to the attempt caller with strict no-store cache control. Source contract from certifications_api v2 without asserting deployed runtime availability.','headers':{'Cache-Control':{'description':'Strict no-store cache control enforced by shared presentation middleware.','schema':{'type':'string','example':'private, no-store'}},'X-Content-Type-Options':{'description':'Content type sniffing protection.','schema':{'type':'string','example':'nosniff'}}},'content':{'image/png':{'schema':{'type':'string','format':'binary'}}}},'401':{'description':'Authentication required.'},'403':{'description':'Attempt caller mismatch or unauthorized.'},'404':{'description':'Attempt, question version, or visual not found.'},'503':{'description':'Visual store unavailable.'}}
    elif path=='/studies/{study_id}/questions/{question_id}/visual' and method=='post':
     responses={'403':{'description':'Caller does not own this study question.'},'404':{'description':'Question not found.'},'409':{'description':'reused_question_immutable: reused questions cannot be mutated or have visuals altered.'},'422':{'description':'deprecated_visual_endpoint: direct visual_spec rendering is obsolete; use 2-stage prepare (/visual_jobs) and upload (/visuals).'}}
    else:
     schema_map={
      ('/studies','get'):{'$ref':'#/components/schemas/Certifications_StudyHistoryPage'},
      ('/studies','post'):{'$ref':'#/components/schemas/Certifications_StudySummary'},
      ('/studies/prepared','post'):{'$ref':'#/components/schemas/Certifications_StudyDetail'},
      ('/studies/{study_id}','get'):{'$ref':'#/components/schemas/Certifications_StudyDetail'},
      ('/studies/{study_id}','patch'):{'$ref':'#/components/schemas/Certifications_StudySummary'},
      ('/studies/{study_id}/sources','post'):{'$ref':'#/components/schemas/Certifications_SourceSummary'},
      ('/studies/{study_id}/sources/{source_id}','get'):{'$ref':'#/components/schemas/Certifications_SourceSummary'},
      ('/studies/{study_id}/sources/{source_id}/selection','patch'):{'$ref':'#/components/schemas/Certifications_SourceSummary'},
      ('/studies/{study_id}/analysis','post'):{'$ref':'#/components/schemas/Certifications_AnalysisSummary'},
      ('/studies/{study_id}/analysis','get'):{'$ref':'#/components/schemas/Certifications_AnalysisSummary'},
      ('/studies/{study_id}/estimate','get'):{'$ref':'#/components/schemas/Certifications_EstimateResponse'},
      ('/studies/{study_id}/generations','post'):{'$ref':'#/components/schemas/Certifications_GenerationJobSummary'},
      ('/generations/{job_id}','get'):{'$ref':'#/components/schemas/Certifications_GenerationJobSummary'},
      ('/generations/{job_id}/stop','post'):{'$ref':'#/components/schemas/Certifications_GenerationJobSummary'},
      ('/generations/{job_id}/resume','post'):{'$ref':'#/components/schemas/Certifications_GenerationJobSummary'},
      ('/studies/{study_id}/questions','get'):{'type':'object','required':['items'],'properties':{'items':{'type':'array','items':{'oneOf':[{'$ref':'#/components/schemas/Certifications_AuthorQuestionPreview'},{'$ref':'#/components/schemas/Certifications_AuthorQuestion'}]}}}},
      ('/studies/{study_id}/questions/{question_id}','get'):{'$ref':'#/components/schemas/Certifications_AuthorQuestion'},
      ('/studies/{study_id}/questions/{question_id}/answer-reveal','post'):{'$ref':'#/components/schemas/Certifications_AuthorQuestion'},
      ('/studies/{study_id}/questions/reuse','post'):{'$ref':'#/components/schemas/Certifications_ReuseQuestionsResult'},
      ('/studies/{study_id}/draft-adoption','post'):{'$ref':'#/components/schemas/Certifications_QuizLifecycle'},
      ('/studies/{study_id}/finalization','post'):{'$ref':'#/components/schemas/Certifications_QuizLifecycle'},
      ('/studies/{study_id}/questions','post'):{'$ref':'#/components/schemas/Certifications_AuthorQuestion'},
      ('/studies/{study_id}/questions/import','post'):{'$ref':'#/components/schemas/Certifications_CsvImportResult'},
      ('/studies/{study_id}/questions/{question_id}','patch'):{'$ref':'#/components/schemas/Certifications_AuthorQuestion'},
      ('/studies/{study_id}/questions/{question_id}/visual_jobs','post'):{'$ref':'#/components/schemas/Certifications_PreparedVisualJobResult'},
      ('/studies/{study_id}/questions/{question_id}/visuals','post'):{'$ref':'#/components/schemas/Certifications_UploadVisualReceipt'},
      ('/studies/{study_id}/questions/{question_id}/visual','post'):{'$ref':'#/components/schemas/Certifications_QuestionVisual'},
      ('/catalog','get'):{'$ref':'#/components/schemas/Certifications_CatalogPage'},
      ('/catalog/questions','get'):{'type':'object','properties':{'items':{'type':'array','items':{'$ref':'#/components/schemas/Certifications_PublicQuestionPreview'}}}},
      ('/quizzes/{quiz_id}','get'):{'$ref':'#/components/schemas/Certifications_PublicQuizDetail'},
      ('/quizzes/{quiz_id}/statistics','get'):{'$ref':'#/components/schemas/Certifications_PublicQuizStats'},
      ('/quizzes/{quiz_id}/summary','get'):{'$ref':'#/components/schemas/Certifications_OwnerQuizSummary'},
      ('/studies/{study_id}/tags/suggestions','get'):{'type':'object','properties':{'suggestions':{'type':'array','items':{'$ref':'#/components/schemas/Certifications_TagInfo'}}}},
      ('/studies/{study_id}/publication','post'):{'$ref':'#/components/schemas/Certifications_CatalogQuizSummary'},
      ('/certificates','get'):{'$ref':'#/components/schemas/Certifications_CertificatePage'},
      ('/me/identity','get'):{'$ref':'#/components/schemas/Certifications_HolderIdentity'},
      ('/me/identity','put'):{'$ref':'#/components/schemas/Certifications_HolderIdentity'},
      ('/quizzes/{quiz_id}/attempts','post'):{'$ref':'#/components/schemas/Certifications_AttemptView'},
      ('/attempts','get'):{'$ref':'#/components/schemas/Certifications_AttemptHistoryPage'},
      ('/attempts/{attempt_id}','get'):{'$ref':'#/components/schemas/Certifications_AttemptView'},
      ('/attempts/{attempt_id}/answers/{question_id}','put'):{'type':'object','properties':{'saved':{'type':'boolean'}}},
      ('/attempts/{attempt_id}/events','post'):{'type':'object','properties':{'recorded':{'type':'integer'}}},
      ('/attempts/{attempt_id}/submit','post'):{'$ref':'#/components/schemas/Certifications_AttemptResults'},
      ('/attempts/{attempt_id}/results','get'):{'$ref':'#/components/schemas/Certifications_AttemptResults'},
      ('/attempts/{attempt_id}/certificate','get'):{'$ref':'#/components/schemas/Certifications_CertificateRecord'},
      ('/attempts/{attempt_id}/certificate','post'):{'$ref':'#/components/schemas/Certifications_CertificateRecord'},
      ('/certificates/{certificate_code}','get'):{'$ref':'#/components/schemas/Certifications_PublicCertificateVerification'},
      ('/admin/settings','get'):{'type':'object','properties':{'items':{'type':'array','items':{'$ref':'#/components/schemas/Certifications_RuntimeSettingItem'}}}},
      ('/admin/settings','patch'):{'type':'object','properties':{'items':{'type':'array','items':{'$ref':'#/components/schemas/Certifications_RuntimeSettingItem'}}}},
      ('/admin/statistics','get'):{'$ref':'#/components/schemas/Certifications_AdminStatistics'},
      ('/admin/holders/{holder_id}','patch'):{'$ref':'#/components/schemas/Certifications_HolderIdentity'},
     }
     sc=schema_map.get((path,method),{'type':'object','additionalProperties':True})
     status_code='201' if method=='post' and (path.endswith('/attempts') or path.endswith('/prepared') or path.endswith('/sources') or path.endswith('/generations') or path.endswith('/certificate') or path.endswith('/visual_jobs') or path.endswith('/visuals') or path=='/studies' or path.endswith('/questions')) else '204' if method=='delete' and path.endswith('/{question_id}') else '200'
     if path=='/attempts/{attempt_id}/certificate':status_code='200'
     if status_code=='204':
      responses={'204':{'description':'Operation completed. The response has no body.'}}
     else:
      responses={status_code:{'description':'Operation result.','content':{'application/json':{'schema':sc}}}}
     responses['404']={'description':'Resource not found.'}
     responses['422']={'description':'Input validation failed.'}
    if path=='/attempts/{attempt_id}/certificate' and method=='get':
     desc='Read the existing certificate for an attempt owned by the authenticated caller, including revoked records. Never issues a certificate, confirms holder identity or renders files. Genuine owned absence is 404 certificate_not_found; a missing attempt is 404 not_found; another owner is 403 forbidden; storage failure is 503 service_unavailable. Return the persisted certificate snapshot independently of current issuance eligibility.'
     responses={'200':{'description':'Existing certificate snapshot, active or revoked.','content':{'application/json':{'schema':sc}}},'401':{'description':'Authentication required.'},'403':{'description':'The caller does not own this attempt.'},'404':{'description':'certificate_not_found for an owned attempt with no certificate; not_found for a missing attempt.'},'503':{'description':'Required storage is unavailable; absence was not established.'}}
    if path=='/certificates' and method=='get':
     desc='Read only the authenticated account’s already issued certificates, including active and revoked records. Stable issued_at descending then id descending. This read never issues a certificate or confirms a holder name. No answers, internal account identifiers or private activity details are returned.'
     params=[{'name':'limit','in':'query','required':False,'schema':{'type':'integer','minimum':1,'maximum':50,'default':20}},{'name':'offset','in':'query','required':False,'schema':{'type':'integer','minimum':0,'default':0}}]
     responses['401']={'description':'Authentication required.'};responses['403']={'description':'Invalid or expired authenticated session.'}
    if path in ('/studies/{study_id}/draft-adoption','/studies/{study_id}/finalization','/studies/{study_id}/questions/{question_id}/answer-reveal'):
     desc={'/studies/{study_id}/draft-adoption':'Explicitly continue an owned ambiguous legacy draft. Requires the current quiz version (explicit null only for an empty legacy quiz). Preserves saved content, visibility and retention; finalized quizzes cannot be reopened.', '/studies/{study_id}/finalization':'Explicitly finish the current owned nonempty draft while retaining private/public visibility. Freezes the saved immutable version; creates no attempt and reveals no answers. Publication and Start consent remain separate decisions.', '/studies/{study_id}/questions/{question_id}/answer-reveal':'Explicitly acknowledge permanent practice-only eligibility before reading the selected draft answer key. Atomically records advance knowledge for the actor, quiz and exact immutable question version before returning AuthorQuestion. Does not disclose another question or affect another actor. Normal submitted results review is separate.'}[path]
     responses.update({'401':{'description':'Signed-in session required.'},'403':{'description':'Caller does not own this study.'},'409':{'description':'quiz_not_editable, quiz_version_changed, question_version_changed or generation_in_progress: reload the owned current state.'},'410':{'description':'Abandoned study expired.'}})
    if method=='get' and path in ('/studies/{study_id}/questions','/studies/{study_id}/questions/{question_id}'):
     responses['428']={'description':'answer_reveal_confirmation_required: obtain explicit practice-only consent with answer-reveal before accessing draft keys. Preview remains answer-neutral.'}
     responses['409']={'description':'quiz_not_editable or question_version_changed. Active quiz content is immutable.'}
    if path=='/quizzes/{quiz_id}/attempts' and method=='post':
     responses['409']={'description':'quiz_not_finalized: explicitly finish the draft before starting an attempt.'}
    if path=='/studies/{study_id}/publication' and method=='post':
     responses['409']={'description':'quiz_version_changed, generation_in_progress or immutable_quiz_metadata. Active private quizzes may publish only frozen content with title/tags omitted.'}
    if path=='/attempts/{attempt_id}/certificate' and method=='post':
     responses['403']={'description':'answer_knowledge_practice_only or retained legacy creator_practice_only. Existing issued/revoked records remain idempotently retrievable.'}
    deprecated=path=='/studies/{study_id}/questions/{question_id}/visual' and method=='post'
    operation('certifications',path,method,method.upper()+' '+path,desc,params,body,responses,str(f.relative_to(a.workspace))+':'+str(text[:match.start()].count('\n')+1),deprecated=deprecated)

def rust_cortex(repo):
 source=repo/'src/presentation'
 if not source.exists():return set(),set()
 main=repo/'src/main.rs'
 selected=set(re.findall(r'cortex_api::presentation::(\w+)::router',main.read_text())) if main.exists() else set()
 if not selected and (source/'mod.rs').exists():
  mod_text=(source/'mod.rs').read_text()
  app_fn=mod_text[mod_text.find('pub fn app_router'):] if 'pub fn app_router' in mod_text else mod_text
  selected=set(re.findall(r'(\w+)::(?:router\w*|routes)\(',app_fn))
 if not selected:
  gaps.append({'app':'cortex','gaps':['Cortex router composition is unresolved; source review is required.']})
  return set(),set()
 # Only the public API/model source tree is inspected. DAL credentials are not models.
 texts={f:f.read_text() for base in [source,repo/'src/domain/models',repo/'src/domain/services'] for f in base.rglob('*.rs')}
 declarations={};names={};local={};new=set()
 def block(text,start,left='{',right='}'):
  depth=1;i=start;quoted=False
  while i<len(text) and depth:
   if text[i]=='"' and (i==0 or text[i-1]!='\\'):quoted=not quoted
   if not quoted:
    if text[i]==left:depth+=1
    elif text[i]==right:depth-=1
   i+=1
  return text[start:i-1],i
 def without_test_modules(text):
  marker=re.compile(r'(?m)^[ \t]*#\[\s*cfg\s*\(\s*test\s*\)\s*\][ \t]*\r?\n[ \t]*(?:pub\s+)?mod\s+\w+\s*\{')
  while match:=marker.search(text):
   opening=text.find('{',match.start(),match.end())
   depth=1;i=opening+1;line_comment=False;block_comment=0;string=False;escape=False;raw_end=None
   while i<len(text) and depth:
    if raw_end is not None:
     end=text.find(raw_end,i)
     if end<0:break
     i=end+len(raw_end);raw_end=None;continue
    if line_comment:
     if text[i]=='\n':line_comment=False
     i+=1;continue
    if block_comment:
     if text.startswith('/*',i):block_comment+=1;i+=2;continue
     if text.startswith('*/',i):block_comment-=1;i+=2;continue
     i+=1;continue
    if string:
     if escape:escape=False
     elif text[i]=='\\':escape=True
     elif text[i]=='"':string=False
     i+=1;continue
    if text.startswith('//',i):line_comment=True;i+=2;continue
    if text.startswith('/*',i):block_comment=1;i+=2;continue
    prefix=i+1 if text.startswith('br',i) else i
    if text[prefix]=='r':
     end=prefix+1
     while end<len(text) and text[end]=='#':end+=1
     if end<len(text) and text[end]=='"':
      raw_end='"'+text[prefix+1:end];i=end+1;continue
    if text[i]=='"':string=True;i+=1;continue
    if text[i]=="'":
     character=re.match(r"'(?:\\.|[^'\\])'",text[i:])
     if character:i+=len(character.group(0));continue
    if text[i]=='{':depth+=1
    elif text[i]=='}':depth-=1
    i+=1
   if depth:break
   text=text[:match.start()]+text[i:]
  return text
 texts={f:without_test_modules(text) for f,text in texts.items()}
 for f,text in texts.items():
  for m in re.finditer(r'(?P<attrs>(?:(?:#\[[^\]]*\]|///[^\n]*)\s*)*)(?:pub\s+)?(?P<kind>struct|enum)\s+(?P<name>\w+)(?:<[^>]*>)?\s*\{',text):
   attrs=m['attrs']
   if 'Deserialize' not in attrs and 'Serialize' not in attrs:continue
   body,_=block(text,m.end());name=m['name'];key='Cortex_'+str(f.relative_to(repo).with_suffix('')).replace('/','_')+'_'+name
   declarations[key]=(f,m['kind'],attrs,body);local[f,name]=key;names.setdefault(name,key);new.add(key)
   components[key]={}
 def typ(value,f):
  value=re.sub(r"^&(?:'\w+\s+)?",'',value.strip())
  value=re.sub(r'\s+','',value).replace('serde_json::','')
  if value.startswith('Option<'):return {'anyOf':[typ(value[7:-1],f),{'type':'null'}]}
  if value.startswith('Vec<'):return {'type':'array','items':typ(value[4:-1],f)}
  if value in ['String','str']:return {'type':'string'}
  if value=='Uuid':return {'type':'string','format':'uuid'}
  if value.startswith('DateTime<'):return {'type':'string','format':'date-time'}
  if value in ['u8','u16','u32','u64','usize','i16','i32','i64']:return {'type':'integer'}
  if value in ['f32','f64']:return {'type':'number'}
  if value=='bool':return {'type':'boolean'}
  name=value.split('::')[-1];key=local.get((f,name),names.get(name))
  return {'$ref':'#/components/schemas/'+key} if key else {}
 for key,(f,kind,attrs,body) in declarations.items():
  if kind=='enum':
   clean=re.sub(r'#\[[^\]]*\]|//[^\n]*','',body)
   if re.fullmatch(r'[\w\s,]+',clean):
    values=[v.strip() for v in clean.split(',') if v.strip()]
    if 'rename_all = "snake_case"' in attrs:values=[re.sub(r'(?<!^)(?=[A-Z])','_',v).lower() for v in values]
    model={'type':'string','enum':values}
    default_variant=re.search(r'#\[\s*default\s*\]\s*(\w+)',body)
    if default_variant:
     default=default_variant[1]
     if 'rename_all = "snake_case"' in attrs:default=re.sub(r'(?<!^)(?=[A-Z])','_',default).lower()
     if default in values:model['default']=default
    components[key]=model
   continue
  props={};required=[];field_attrs=''
  for line in body.splitlines():
   line=line.strip()
   if line.startswith('#['):field_attrs+=line;continue
   match=re.match(r'(?:pub\s+)?(\w+):\s*(.+),$',line)
   if not match:continue
   name,value=match.groups();rename=re.search(r'rename\s*=\s*"([^"]+)"',field_attrs)
   if rename:name=rename[1]
   if 'flatten' in field_attrs:
    # Flattened shapes cannot be claimed as an extra JSON field.
    components[key].setdefault('x-discovery-gaps',[]).append('Flattened fields need central review.')
    field_attrs='';continue
   props[name]=typ(value,f)
   # Serde's bare default on bool is Rust's false; do not infer defaults
   # for custom default functions or other types.
   if value.strip()=='bool' and re.search(r'#\[\s*serde\s*\(\s*default\s*\)\s*\]',field_attrs):props[name]['default']=False
   # This response DTO serializes every Option key (no serde skip attribute),
   # so these nullable response properties are present even when their value is null.
   serialized_nullable_presence=(key.endswith('_AndroidAvailabilityData') and value.startswith('Option<') and 'skip_serializing_if' not in field_attrs)
   if (not value.startswith('Option<') or serialized_nullable_presence) and 'default' not in field_attrs:required.append(name)
   field_attrs=''
  model={'type':'object','properties':props,**({'required':required} if required else {})}
  if 'deny_unknown_fields' in attrs:model['additionalProperties']=False
  if components[key].get('x-discovery-gaps'):model['x-discovery-gaps']=components[key]['x-discovery-gaps']
  components[key]=model
 old_doc=json.loads(OUT.read_text()) if OUT.exists() else {}
 def refs(value):
  if isinstance(value,dict):
   ref=value.get('$ref','')
   if ref.startswith('#/components/schemas/'):yield ref.rsplit('/',1)[-1]
   for child in value.values():yield from refs(child)
  elif isinstance(value,list):
   for child in value:yield from refs(child)
 old=set(refs({p:v for p,v in old_doc.get('paths',{}).items() if p.startswith('/apps/cortex/v1/')}))
 pending=list(old)
 while pending:
  for ref in refs(old_doc.get('components',{}).get('schemas',{}).get(pending.pop(),{})):
   if ref not in old:old.add(ref);pending.append(ref)
 for path in list(operations):
  if path.startswith('/apps/cortex/v1/'):
   operations.pop(path);seen.difference_update({entry for entry in seen if entry[0]==path})
 for f,text in texts.items():
  if f.parent!=source or f.stem not in selected:continue
  handlers={}
  for match in re.finditer(r'async fn (\w+)\s*\(',text):
   signature,end=block(text,match.end(),'(',')');tail=text[end:text.find('{',end)];handlers[match[1]]=(signature,tail)
  for match in re.finditer(r'\.route\(\s*"([^"]+)"\s*,',text):
   path=match[1];expr,_=block(text,match.end(),'(',')')
   for method_match in re.finditer(r'\b(get|post|put|patch|delete|head|options)\(',expr):
    method=method_match[1];rest=expr[method_match.end():].lstrip();handler_match=re.match(r'(?:\w+::)*(\w+)',rest)
    signature,tail=handlers.get(handler_match[1],('','')) if handler_match else ('','')
    if rest.startswith('|'):signature=rest[1:rest.find('|',1)]
    params=[];body=None
    for name in re.findall(r'\{(\w+)\}',path):
     params.append({'name':name,'in':'path','required':True,'schema':{'type':'string',**({'format':'uuid'} if 'Path<' in signature and 'Uuid' in signature else {})}})
    query=re.search(r'Query<([^>]+)>',signature)
    if query:
     schema_ref=typ(query[1],f).get('$ref','').rsplit('/',1)[-1];model=components.get(schema_ref,{})
     params += [{'name':name,'in':'query','required':name in model.get('required',[]),'schema':value} for name,value in model.get('properties',{}).items()]
    data=re.search(r'Json<([^>]+)>',signature)
    if data:body={'required':True,'content':{'application/json':{'schema':typ(data[1],f)}}}
    if 'Multipart' in signature:
     multipart_properties={'file':{'type':'string','format':'binary'},'app_id':{'type':'string','example':'cortex'}}
     # Dictation is transient and intentionally has no upload-mode flags.
     # The regular /files endpoint retains its optional upload controls.
     if path != '/voice/transcriptions':multipart_properties['temporary']={'type':'boolean','default':False}
     body={'required':True,'content':{'multipart/form-data':{'schema':{'type':'object','required':['file','app_id'],'additionalProperties':False,'properties':multipart_properties}}}}
    hname=handler_match[1] if handler_match else ''
    if hname=='create_child':
     responses={'201':{'description':'Child run created.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('ChildRun',f)}}}}},'400':{'description':'Cortex validation or business error.'},'404':{'description':'Parent session or child run not found.'},'409':{'description':'Child run state conflict.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='child_detail':
     responses={'200':{'description':'Child run loaded.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('ChildRun',f)}}}}},'404':{'description':'Child run not found.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='append_event':
     responses={'200':{'description':'Child run event recorded.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('ChildRunEvent',f)}}}}},'400':{'description':'Cortex validation or business error.'},'404':{'description':'Child run not found.'},'409':{'description':'Event sequence conflict.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='cancel':
     responses={'202':{'description':'Cancellation requested.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('ChildRunEvent',f)}}}}},'404':{'description':'Child run not found.'},'409':{'description':'Child run already terminal.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='create_action':
     responses={'201':{'description':'Action approval requested.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('ChildRunEvent',f)}}}}},'400':{'description':'Cortex validation or business error.'},'404':{'description':'Child run not found.'},'409':{'description':'Action conflict.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='answer_action':
     responses={'200':{'description':'Action decision recorded.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('ChildRunEvent',f)}}}}},'400':{'description':'Cortex validation or business error.'},'404':{'description':'Action or child run not found.'},'409':{'description':'Action already answered or conflict.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='create_bound_child':
     responses={'201':{'description':'Bound child run registered.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('BoundChildView',f)}}}}},'200':{'description':'Existing bound child run returned.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('BoundChildView',f)}}}}},'400':{'description':'Cortex validation or business error.'},'404':{'description':'Parent session or output not found.'},'409':{'description':'Child run state conflict.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='create_output_action':
     responses={'201':{'description':'Output action approval requested.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('OutputActionView',f)}}}}},'200':{'description':'Existing output action returned.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('OutputActionView',f)}}}}},'400':{'description':'Cortex validation or business error.'},'404':{'description':'Parent session or output not found.'},'409':{'description':'Action conflict.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='get_output_action':
     responses={'200':{'description':'Output action loaded.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('OutputActionView',f)}}}}},'404':{'description':'Output action not found.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='answer_output_action':
     responses={'200':{'description':'Output action decision recorded.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('OutputActionView',f)}}}}},'400':{'description':'Cortex validation or business error.'},'404':{'description':'Output action not found.'},'409':{'description':'Output action already answered or conflict.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='claim_output_action':
     responses={'200':{'description':'Output action claimed.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('OutputActionView',f)}}}}},'400':{'description':'Cortex validation or business error.'},'404':{'description':'Output action not found.'},'409':{'description':'Output action conflict or already claimed.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='transcribe':
     responses={
      '200':{'description':'Audio was transcribed. No file or memory record is created.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':{'type':'object','required':['text'],'properties':{'text':{'type':'string'}}}}}}}},
      '400':{'description':'Malformed multipart data, missing fields, or invalid app identity.'},
      '403':{'description':'Gateway session or app authorization failed.'},
      '413':{'description':'Uploaded audio exceeds the configured request or audio duration limit.'},
      '415':{'description':'The uploaded file is not a supported audio type.'},
      '422':{'description':'Audio contained no recognizable speech (process 1063).'},
      '503':{'description':'The transcription worker or required service is unavailable.'}}
     unknown=[]
    elif hname=='heartbeat_session':
     responses={'200':{'description':'Remote session heartbeat accepted.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':typ('RemoteCliHeartbeatView',f)}}}}},'400':{'description':'Invalid remote session identifier.'},'403':{'description':'Gateway session or administrator authorization failed.'},'404':{'description':'Remote session not found.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='tool_result':
     responses={'202':{'description':'Tool result accepted.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':{'type':'object','required':['session_id','output_id','call_id'],'properties':{'session_id':{'type':'string','format':'uuid'},'output_id':{'type':'string','format':'uuid'},'call_id':{'type':'string','format':'uuid'}}}}}}}},'400':{'description':'Cortex validation or business error.'},'404':{'description':'Chat session or output not found.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable.'}}
     unknown=[]
    elif hname=='tool_progress':
     progress_data={
      'type':'object',
      'required':['protocol_version','session_id','output_id','call_id','name','state','remaining_ms'],
      'additionalProperties':False,
      'properties':{
       'protocol_version':{'type':'integer','enum':[1]},
       'session_id':{'type':'string','format':'uuid'},
       'output_id':{'type':'string','format':'uuid'},
       'call_id':{'type':'string','format':'uuid'},
       'name':{'$ref':'#/components/schemas/Cortex_src_domain_models_tools_ToolName'},
       'state':{'type':'string','enum':['awaiting_approval','running']},
       'remaining_ms':{'type':'integer','minimum':1},
      },
     }
     progress_envelope={
      'type':'object','required':['message','data'],
      'properties':{'message':{'type':'string'},'data':progress_data},
     }
     responses={
      '200':{'description':'Tool progress accepted.','content':{'application/json':{'schema':progress_envelope}}},
      '400':{'description':'Invalid tool-progress data or the turn deadline expired.'},
      '403':{'description':'Gateway session or administrator authorization failed.'},
      '404':{'description':'Chat session or output not found.'},
      '409':{'description':'The output is no longer running or the bound tool call changed.'},
      '503':{'description':'A required service is unavailable.'},
      '422':{'description':'Request validation failed.'},
     }
     unknown=[]
    elif hname=='graph':
     responses={'200':{'description':'Memory graph loaded.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':{'type':'object','required':['nodes','edges'],'properties':{'nodes':{'type':'array','items':{'type':'object'}},'edges':{'type':'array','items':{'type':'object'}}},'additionalProperties':True}}}}}},'400':{'description':'Invalid query parameters.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'Upstream memory service unavailable.'}}
     unknown=['Upstream memory graph node and edge metadata fields vary by memory type and are passed through.']
    elif hname=='node':
     responses={'200':{'description':'Memory graph node loaded.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':{'type':'object','required':['nodes','edges','node'],'properties':{'nodes':{'type':'array','items':{'type':'object'}},'edges':{'type':'array','items':{'type':'object'}},'node':{'type':'object'}},'additionalProperties':True}}}}}},'400':{'description':'Invalid query parameters.'},'404':{'description':'Node not found.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'Upstream memory service unavailable.'}}
     unknown=['Upstream memory graph node and edge metadata fields vary by memory type and are passed through.']
    else:
     unknown=['Response data is built by Cortex code; detailed data shape requires central review.']
     responses={'200':{'description':'Cortex result in the message/data envelope. Consult the linked handler for the data shape.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':{}}}}}},'400':{'description':'Cortex validation or business error. data.error_number identifies the process.'},'403':{'description':'Gateway session or administrator authorization failed.'},'503':{'description':'A required service is unavailable. data.error_number identifies the process.'}}
     if method=='post':responses['201']=responses.pop('200');responses['201']['description']='Resource or chat created. A streaming chat uses an SSE response instead.'
     declared=re.search(r'Envelope<',tail)
     known=None
     if declared:
      data_type,_=block(tail,declared.end(),'<','>');known=typ(data_type,f)
     elif rest.startswith('|'):
      constructor=re.search(r'Envelope::new\(\s*"[^"]*"\s*,\s*(\w+)::(?:from|new)\(',rest)
      if constructor:known=typ(constructor[1],f)
     if known:
      for response in responses.values():
       content=response.get('content',{}).get('application/json')
       if content:content['schema']['properties']['data']=known
      unknown=[]
     if hname=='items':
      responses['400']={'description':'Invalid grouped-page query (HTTP 400 INVALID_DATA, error_number 1003): group_page=true requires source chat, file, person, or topic and no nonempty group_id. Malformed or mismatched group-page cursors are also rejected.','content':{'application/json':{'schema':{'type':'object','required':['message','data'],'properties':{'message':{'type':'string'},'data':{'type':'object','required':['error_number'],'properties':{'error_number':{'type':'integer','enum':[1003]}}}}}}}}
    if method=='post' and path=='/files':
     responses['200']={'description':'Upload could not be saved. The notice number explains why; no file_id is returned.'}
    if method=='get' and (path=='/logs/stream' or path.endswith('/events') or path.endswith('/commands')):
     responses['200']={'description':'Live SSE events. Stage streams emit session_id and output_id in the initial event and support Last-Event-ID/after/cursor resumption. Logs require administrator access.','content':{'text/event-stream':{'schema':{'type':'string'}}}};unknown=[]
     if path.endswith('/children/{child_id}/events'):
      responses['404']={'description':'Parent session or child run not found.'}
    elif method=='get' and path=='/files/{file_id}/content':
     responses['200']={'description':'Stored file bytes. Content-Type follows the stored file.','content':{'*/*':{'schema':{'type':'string','format':'binary'}}}};unknown=[]
    if method=='post' and path in ['/chats','/chats/{session_id}/inputs']:
     responses['200']={'description':'When stream=true, live progress, stage (initial event emits session_id and output_id), answer and terminal SSE events.','content':{'text/event-stream':{'schema':{'type':'string'}}}}
    operation('cortex',path,method,method.upper()+' '+path,'Cortex Rust v2. The gateway owns authentication and supplies identity. Requests stay JSON except multipart file uploads. Model context format does not change the HTTP contract.',params,body,responses,str(f.relative_to(a.workspace))+':'+str(text[:match.start()].count('\n')+1),unknown=unknown)
    # Axum's `get(handler)` also serves HEAD with the response body removed.
    # Preserve that source-backed behavior for the two APK routes without
    # broadening every discovered GET operation or claiming generic HEAD support.
    if method=='get' and path in ('/downloads/android','/downloads/android/apk'):
     head_responses={'200':{'description':'Successful HEAD metadata response; the response has no body.'}}
     if path=='/downloads/android/apk':
      head_responses.update({'404':{'description':'APK release is not configured or the stored artifact is missing.'},'503':{'description':'APK release configuration or storage metadata probe is unavailable.'}})
     else:
      head_responses['503']={'description':'Storage metadata probe is unavailable.'}
     operation('cortex',path,'head','HEAD '+path,'HEAD uses the corresponding GET route and returns its status and headers without a response body.',params,None,head_responses,str(f.relative_to(a.workspace))+':'+str(text[:match.start()].count('\n')+1),unknown=[])
 return new,old


def rust_autodroid(repo):
 if not (repo/'lib/presentation/mod.rs').exists():return
 def sref(name):
  return {'$ref':'#/components/schemas/'+name}
 def nullable(schema):
  return {'anyOf':[schema,{'type':'null'}]}
 def envelope(data_schema, code_const=None):
  msg_props={
   'code':{'type':'string',**({'const':code_const} if code_const else {})},
   'text':{'type':'string'},
   'details':nullable({'type':'object'}),
  }
  return {
   'type':'object',
   'required':['message','data'],
   'properties':{
    'message':{'type':'object','required':['code','text'],'properties':msg_props},
    'data':data_schema,
   },
  }
 def obj_schema(props, required=None):
  out={'type':'object','properties':props}
  if required:out['required']=required
  return out
 s_str={'type':'string'}
 s_nstr=nullable(s_str)
 s_int={'type':'integer'}
 s_nint=nullable(s_int)
 s_num={'type':'number'}
 s_bool={'type':'boolean'}
 s_obj={'type':'object'}
 s_nobj=nullable(s_obj)
 s_str_arr={'type':'array','items':s_str}
 s_obj_arr={'type':'array','items':s_obj}
 s_dt={'type':'string','format':'date-time'}
 s_ndt=nullable(s_dt)

 # Core envelope and health/version schemas
 components['AutodroidErrorEnvelope']=envelope({'type':'null'})
 components['AutodroidHealthData']=obj_schema({
  'app_id':{'type':'string','const':'autodroid'},
  'service':{'type':'string','const':'autodroid-cloud'},
  'status':{'type':'string','example':'ok'},
  'environment':{'type':'string','example':'production'},
 },['app_id','service','status','environment'])
 components['AutodroidStorageComponentStatus']=obj_schema({
  'backend':s_str,
  'target':s_str,
  'status':s_str,
 },['backend','target','status'])
 components['AutodroidStorageReadiness']=obj_schema({
  'primary':sref('AutodroidStorageComponentStatus'),
  'couchdb':nullable(sref('AutodroidStorageComponentStatus')),
 },['primary'])
 components['AutodroidReadyData']=obj_schema({
  'app_id':{'type':'string','const':'autodroid'},
  'service':{'type':'string','const':'autodroid-cloud'},
  'status':{'type':'string','example':'ready'},
  'storage':sref('AutodroidStorageReadiness'),
 },['app_id','service','status','storage'])
 components['AutodroidVersionData']=obj_schema({
  'app_id':{'type':'string','const':'autodroid'},
  'service':{'type':'string','const':'autodroid-cloud'},
  'version':s_str,
  'deployed_at':{'type':'string','format':'date-time','description':'Deployment timestamp formatted in ICT (UTC+07:00).'},
 },['app_id','service','version','deployed_at'])

 # Allocation policy, engines, commands, stats
 components['AutodroidAllocationPolicy']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_nstr,
  'name':s_str,
  'mode':{'type':'string','enum':['manual','automatic']},
  'strategy':s_str,
  'default_group_id':s_nstr,
  'max_concurrent_runs_per_device':s_int,
  'require_healthy_transport':s_bool,
  'max_parallel_emulators':s_int,
  'max_cpu_percent':s_num,
  'min_free_memory_mb':s_int,
  'idle_emulator_release_seconds':s_int,
  'selected_device_ids':s_str_arr,
  'is_default':s_bool,
  'created_at':s_str,
  'updated_at':s_str,
 },['id','name','mode','strategy','max_concurrent_runs_per_device','require_healthy_transport','max_parallel_emulators','max_cpu_percent','min_free_memory_mb','idle_emulator_release_seconds','selected_device_ids','is_default','created_at','updated_at'])
 components['AutodroidUpdateAllocationPolicyRequest']=obj_schema({
  'mode':nullable({'type':'string','enum':['manual','automatic']}),
  'strategy':s_nstr,
  'default_group_id':s_nstr,
  'max_concurrent_runs_per_device':s_nint,
  'require_healthy_transport':nullable(s_bool),
  'max_parallel_emulators':s_nint,
  'max_cpu_percent':nullable(s_num),
  'min_free_memory_mb':s_nint,
  'idle_emulator_release_seconds':s_nint,
  'selected_device_ids':nullable(s_str_arr),
 })
 components['AutodroidCloudEngineView']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_str,
  'name':s_str,
  'hostname':s_nstr,
  'engine_version':s_nstr,
  'status':s_str,
  'capabilities':s_obj,
  'allocation_policy':s_obj,
  'queue_paused':s_bool,
  'last_heartbeat_at':s_nstr,
  'enrolled_at':s_str,
  'disconnected_by':s_nstr,
  'disconnected_at':s_nstr,
  'last_error_code':s_nstr,
  'last_error_text':s_nstr,
  'created_at':s_str,
  'updated_at':s_str,
 },['id','user_uuid_id','name','status','capabilities','allocation_policy','queue_paused','enrolled_at','created_at','updated_at'])
 components['AutodroidEnrollEngineRequest']=obj_schema({
  'engine_id':s_nstr,
  'name':s_str,
  'hostname':s_nstr,
  'engine_version':s_nstr,
  'capabilities':s_nobj,
 },['name'])
 components['AutodroidLocalCloudEnrollRequest']=obj_schema({
  'cloud_base_url':s_nstr,
  'user_uuid_id':s_nstr,
  'engine_id':s_nstr,
  'engine_name':s_nstr,
  'hostname':s_nstr,
  'engine_version':s_nstr,
  'capabilities':s_nobj,
  'engine_token':s_nstr,
  'session_cookie':s_nstr,
  'csrf_token':s_nstr,
 })
 components['AutodroidEnrollEngineResponse']=obj_schema({
  'engine':sref('AutodroidCloudEngineView'),
  'engine_token':s_str,
  'token_type':s_str,
 },['engine','engine_token','token_type'])
 components['AutodroidDeleteEngineResponse']=obj_schema({
  'engine_id':s_str,
  'deleted':s_bool,
 },['engine_id','deleted'])
 components['AutodroidCloudCommandView']=obj_schema({
  'id':s_str,
  'engine_id':s_str,
  'user_uuid_id':s_str,
  'command_type':s_str,
  'payload':s_obj,
  'status':s_str,
  'result':s_nobj,
  'error_code':s_nstr,
  'error_message':s_nstr,
  'dispatched_at':s_nstr,
  'completed_at':s_nstr,
  'created_at':s_str,
  'updated_at':s_str,
 },['id','engine_id','user_uuid_id','command_type','payload','status','created_at','updated_at'])
 components['AutodroidCloudEngineStatsView']=obj_schema({
  'engine_id':s_str,
  'user_uuid_id':s_str,
  'engine_status':s_str,
  'queue_paused':s_bool,
  'cpu_percent':s_num,
  'memory_used_mb':s_int,
  'memory_total_mb':s_int,
  'active_devices':s_int,
  'online_devices':s_int,
  'total_devices':s_int,
  'queued_runs':s_int,
  'running_runs':s_int,
  'pending_decisions':s_int,
  'metrics':s_obj,
  'captured_at':s_nstr,
 },['engine_id','user_uuid_id','engine_status','queue_paused','cpu_percent','memory_used_mb','memory_total_mb','active_devices','online_devices','total_devices','queued_runs','running_runs','pending_decisions','metrics'])
 components['AutodroidAllocationPolicyUpdateResponse']=obj_schema({
  'engine_id':s_str,
  'allocation_policy':s_obj,
  'command':sref('AutodroidCloudCommandView'),
 },['engine_id','allocation_policy','command'])
 components['AutodroidEngineDisconnectRequest']=obj_schema({
  'reason':s_nstr,
 })

 # Devices, groups, emulators, host capacity
 components['AutodroidCloudEngineDeviceView']=obj_schema({
  'id':s_str,
  'engine_id':s_str,
  'user_uuid_id':s_str,
  'device_id':s_str,
  'serial':s_str,
  'display_name':s_str,
  'state':s_str,
  'is_active':s_bool,
  'transport_summary':s_obj,
  'last_seen_at':s_nstr,
  'updated_at':s_str,
 },['id','engine_id','user_uuid_id','device_id','serial','display_name','state','is_active','transport_summary','updated_at'])
 components['AutodroidCloudDeviceGroupView']=obj_schema({
  'id':s_str,
  'engine_id':s_str,
  'user_uuid_id':s_str,
  'group_id':s_str,
  'name':s_str,
  'description':s_nstr,
  'member_device_ids':s_str_arr,
  'is_active':s_bool,
  'updated_at':s_str,
 },['id','engine_id','user_uuid_id','group_id','name','member_device_ids','is_active','updated_at'])
 components['AutodroidCreateDeviceGroupRequest']=obj_schema({
  'group_id':s_nstr,
  'name':s_str,
  'description':s_nstr,
  'member_device_ids':nullable(s_str_arr),
  'is_active':nullable(s_bool),
 },['name'])
 components['AutodroidUpdateDeviceGroupRequest']=obj_schema({
  'name':s_nstr,
  'description':s_nstr,
  'is_active':nullable(s_bool),
 })
 components['AutodroidDeviceGroupMutationResponse']=obj_schema({
  'group':sref('AutodroidCloudDeviceGroupView'),
  'command':sref('AutodroidCloudCommandView'),
 },['group','command'])
 components['AutodroidDeviceGroupDeleteResponse']=obj_schema({
  'engine_id':s_str,
  'group_id':s_str,
  'deleted':s_bool,
  'command':sref('AutodroidCloudCommandView'),
 },['engine_id','group_id','deleted','command'])
 components['AutodroidDeviceTransport']=obj_schema({
  'id':s_str,
  'device_id':s_str,
  'transport_type':s_str,
  'endpoint':s_str,
  'priority':s_int,
  'state':s_str,
  'is_preferred':s_bool,
  'last_connected_at':s_nstr,
  'created_at':s_str,
  'updated_at':s_str,
 },['id','device_id','transport_type','endpoint','priority','state','is_preferred','created_at','updated_at'])
 components['AutodroidDevice']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_nstr,
  'serial':s_str,
  'display_name':s_str,
  'manufacturer':s_nstr,
  'model':s_nstr,
  'android_version':s_nstr,
  'sdk_int':s_nint,
  'hardware_serial':s_nstr,
  'android_id':s_nstr,
  'platform':s_str,
  'is_emulator':s_bool,
  'avd_name':s_nstr,
  'state':s_str,
  'is_active':s_bool,
  'manual_selected':s_bool,
  'automatic_allocation':s_bool,
  'identity_status':{'type':'string','enum':['verified','waiting_identity_confirmation','confirmed_separate']},
  'pending_identity_of':s_nstr,
  'capacity':s_int,
  'active_transport_id':s_nstr,
  'capabilities':s_obj,
  'transports':{'type':'array','items':sref('AutodroidDeviceTransport')},
  'group_ids':s_str_arr,
  'last_seen_at':s_nstr,
  'created_at':s_str,
  'updated_at':s_str,
 },['id','serial','display_name','platform','is_emulator','state','is_active','manual_selected','automatic_allocation','identity_status','capacity','capabilities','transports','group_ids','created_at','updated_at'])
 components['AutodroidDiscoverDevicesResult']=obj_schema({
  'discovered_count':s_int,
  'merged_count':s_int,
  'pending_confirmation_count':s_int,
  'devices':{'type':'array','items':sref('AutodroidDevice')},
 },['discovered_count','merged_count','pending_confirmation_count','devices'])
 components['AutodroidWifiPairRequest']=obj_schema({
  'host':s_str,
  'pairing_port':s_int,
  'pairing_code':s_str,
  'connect_port':s_nint,
 },['host','pairing_port','pairing_code'])
 components['AutodroidWifiConnectRequest']=obj_schema({
  'host':s_str,
  'port':s_int,
 },['host','port'])
 components['AutodroidAdbPairResult']=obj_schema({
  'success':s_bool,
  'endpoint':s_str,
  'connected_endpoint':s_nstr,
  'message':s_str,
 },['success','endpoint','message'])
 components['AutodroidAdbConnectResult']=obj_schema({
  'success':s_bool,
  'endpoint':s_str,
  'message':s_str,
 },['success','endpoint','message'])
 components['AutodroidPairWifiResponse']=obj_schema({
  'pair':sref('AutodroidAdbPairResult'),
  'connect':nullable(sref('AutodroidAdbConnectResult')),
 },['pair'])
 components['AutodroidConfirmIdentityRequest']=obj_schema({
  'action':{'type':'string','enum':['link','separate']},
  'target_device_id':s_nstr,
 },['action'])
 components['AutodroidScreenElement']=obj_schema({
  'resource_id':s_nstr,
  'class_name':s_nstr,
  'text':s_nstr,
  'content_desc':s_nstr,
  'clickable':s_bool,
  'editable':s_bool,
  'scrollable':s_bool,
  'is_dynamic_content':s_bool,
  'container_role':s_nstr,
 })
 components['AutodroidScreenSnapshot']=obj_schema({
  'package_name':s_str,
  'activity_name':s_nstr,
  'title':s_nstr,
  'hierarchy_xml':s_nstr,
  'elements':{'type':'array','items':sref('AutodroidScreenElement')},
  'app_version':s_nstr,
  'android_version':s_nstr,
  'device_id':s_nstr,
  'metadata':s_obj,
 },['package_name'])
 components['AutodroidDeviceActionRequest']=obj_schema({
  'action':s_obj,
  'package_name':s_nstr,
  'from_screen':nullable(sref('AutodroidScreenSnapshot')),
  'to_screen':nullable(sref('AutodroidScreenSnapshot')),
  'from_screen_id':s_nstr,
  'to_screen_id':s_nstr,
  'selector':s_nobj,
 },['action'])
 components['AutodroidDeviceActionResult']=obj_schema({
  'device_id':s_str,
  'endpoint':s_str,
  'transport_type':s_str,
  'output':s_obj,
  'observation_id':s_nstr,
 },['device_id','endpoint','transport_type','output'])
 components['AutodroidAvdInfo']=obj_schema({
  'name':s_str,
  'is_running':s_bool,
  'running_serial':s_nstr,
 },['name','is_running'])
 components['AutodroidHostCapacity']=obj_schema({
  'cpu_percent':s_num,
  'cpu_cores':s_int,
  'total_memory_mb':s_int,
  'available_memory_mb':s_int,
  'used_memory_mb':s_int,
  'running_emulators':s_int,
  'source':s_str,
 },['cpu_percent','cpu_cores','total_memory_mb','available_memory_mb','used_memory_mb','running_emulators','source'])
 components['AutodroidEmulatorListResult']=obj_schema({
  'avds':{'type':'array','items':sref('AutodroidAvdInfo')},
  'capacity':sref('AutodroidHostCapacity'),
  'policy_max_parallel_emulators':s_int,
  'policy_mode':{'type':'string','enum':['manual','automatic']},
 },['avds','capacity','policy_max_parallel_emulators','policy_mode'])
 components['AutodroidEmulatorStartResult']=obj_schema({
  'avd_name':s_str,
  'serial':s_nstr,
  'status':s_str,
  'message':s_str,
 },['avd_name','status','message'])
 components['AutodroidEmulatorStopResult']=obj_schema({
  'avd_name':s_str,
  'serial':s_nstr,
  'stopped':s_bool,
  'message':s_str,
 },['avd_name','stopped','message'])

 # Runs, queue, decisions, input sets, feedback
 components['AutodroidCloudEngineRunView']=obj_schema({
  'id':s_str,
  'engine_id':s_str,
  'user_uuid_id':s_str,
  'run_id':s_str,
  'flow_id':s_nstr,
  'device_id':s_nstr,
  'status':s_str,
  'progress_percent':s_int,
  'summary':s_obj,
  'started_at':s_nstr,
  'finished_at':s_nstr,
  'updated_at':s_str,
 },['id','engine_id','user_uuid_id','run_id','status','progress_percent','summary','updated_at'])
 components['AutodroidCreateRunRequest']=obj_schema({
  'run_id':s_nstr,
  'flow_id':s_nstr,
  'device_id':s_nstr,
  'device_group_id':s_nstr,
  'priority':s_nint,
  'input_payload':s_nobj,
 })
 components['AutodroidRunCreatedResponse']=obj_schema({
  'run':sref('AutodroidCloudEngineRunView'),
  'command':sref('AutodroidCloudCommandView'),
 },['run','command'])
 components['AutodroidRunControlResponse']=obj_schema({
  'engine_id':s_str,
  'run_id':s_str,
  'command':sref('AutodroidCloudCommandView'),
 },['engine_id','run_id','command'])
 components['AutodroidPauseRunRequest']=obj_schema({
  'reason':s_nstr,
  'observed_screen':s_nobj,
 })
 components['AutodroidResumeRunRequest']=obj_schema({
  'observed_screen':s_nobj,
  'observed_account_id':s_nstr,
  'observed_handle':s_nstr,
  'observed_email_hash':s_nstr,
  'sign_in_detected':nullable(s_bool),
  'acknowledge_unknown_outcome':nullable(s_bool),
  'target_gone':nullable(s_bool),
  'target_context':s_nobj,
  'notes':s_nstr,
 })
 components['AutodroidCancelRunRequest']=obj_schema({
  'reason':s_nstr,
 })
 components['AutodroidReprioritizeRequest']=obj_schema({
  'priority':s_int,
 },['priority'])
 components['AutodroidQueueControlResponse']=obj_schema({
  'engine_id':s_str,
  'queue_paused':s_bool,
  'command':sref('AutodroidCloudCommandView'),
 },['engine_id','queue_paused','command'])
 components['AutodroidQueueStopRequest']=obj_schema({
  'reason':s_nstr,
 })
 components['AutodroidUpdateQueueSettingsRequest']=obj_schema({
  'default_decision_wait_seconds':s_int,
 },['default_decision_wait_seconds'])
 components['AutodroidQueueControlState']=obj_schema({
  'is_stopped':s_bool,
  'stopped_reason':s_nstr,
  'stopped_at':s_nstr,
  'stopped_by_user_uuid_id':s_nstr,
  'default_decision_wait_seconds':s_int,
  'updated_at':s_str,
 },['is_stopped','default_decision_wait_seconds','updated_at'])
 components['AutodroidRunStep']=obj_schema({
  'id':s_str,
  'run_id':s_str,
  'flow_step_id':s_nstr,
  'step_order':s_int,
  'step_name':s_str,
  'status':s_str,
  'attempt':s_int,
  'screen_id':s_nstr,
  'intent':s_nobj,
  'output':s_nobj,
  'outcome_kind':s_nstr,
  'repeatable':s_bool,
  'duration_ms':s_nint,
  'device_id':s_nstr,
  'observed_screen':s_nobj,
  'error_code':s_nstr,
  'error_message':s_nstr,
  'started_at':s_nstr,
  'finished_at':s_nstr,
  'created_at':s_str,
  'updated_at':s_str,
 },['id','run_id','step_order','step_name','status','attempt','repeatable','created_at','updated_at'])
 components['AutodroidRunEvent']=obj_schema({
  'id':s_str,
  'run_id':s_str,
  'run_step_id':s_nstr,
  'event_type':s_str,
  'severity':s_str,
  'message':s_str,
  'payload':s_obj,
  'created_at':s_str,
 },['id','run_id','event_type','severity','message','payload','created_at'])
 components['AutodroidDecisionOption']=obj_schema({
  'id':s_str,
  'label':s_str,
  'description':s_nstr,
  'action_hint':s_nobj,
  'is_dangerous':s_bool,
 },['id','label'])
 components['AutodroidPauseNotice']=obj_schema({
  'run_id':s_str,
  'status':s_str,
  'reason':s_str,
  'decision_id':s_nstr,
  'decision_type':s_nstr,
  'question':s_nstr,
  'options':{'type':'array','items':sref('AutodroidDecisionOption')},
  'reserved_device_id':s_nstr,
  'reservation_expires_at':s_nstr,
  'observed_screen':s_nobj,
 },['run_id','status','reason'])
 components['AutodroidRunProgress']=obj_schema({
  'run_id':s_str,
  'status':s_str,
  'device_id':s_nstr,
  'reserved_device_id':s_nstr,
  'reservation_expires_at':s_nstr,
  'pause_reason':s_nstr,
  'pause_requested':s_bool,
  'current_app':s_nstr,
  'current_child_flow_id':s_nstr,
  'current_step_order':s_nint,
  'total_steps':s_int,
  'completed_steps':s_int,
  'failed_steps':s_int,
  'unknown_outcome_steps':s_int,
  'progress_percent':s_int,
  'pending_decision_count':s_int,
  'last_observed_screen':s_nobj,
  'last_event':nullable(sref('AutodroidRunEvent')),
  'active_pause_notice':nullable(sref('AutodroidPauseNotice')),
  'updated_at':s_str,
 },['run_id','status','pause_requested','total_steps','completed_steps','failed_steps','unknown_outcome_steps','progress_percent','pending_decision_count','updated_at'])
 components['AutodroidCloudEngineDecisionView']=obj_schema({
  'id':s_str,
  'engine_id':s_str,
  'user_uuid_id':s_str,
  'decision_id':s_str,
  'run_id':s_str,
  'decision_type':s_str,
  'prompt':s_str,
  'options':s_obj_arr,
  'status':s_str,
  'selected_option':s_nstr,
  'resolved_at':s_nstr,
  'updated_at':s_str,
 },['id','engine_id','user_uuid_id','decision_id','run_id','decision_type','prompt','options','status','updated_at'])
 components['AutodroidAnswerDecisionRequest']=obj_schema({
  'selected_option':s_str,
  'resolution_payload':s_nobj,
 },['selected_option'])
 components['AutodroidDecisionAnsweredResponse']=obj_schema({
  'decision':sref('AutodroidCloudEngineDecisionView'),
  'command':sref('AutodroidCloudCommandView'),
 },['decision','command'])
 components['AutodroidInputSet']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_nstr,
  'flow_id':s_str,
  'name':s_str,
  'values':s_obj,
  'created_at':s_str,
  'updated_at':s_str,
 },['id','flow_id','name','values','created_at','updated_at'])
 components['AutodroidCreateInputSetRequest']=obj_schema({
  'flow_id':s_str,
  'name':s_str,
  'values':s_obj,
 },['flow_id','name','values'])
 components['AutodroidUpdateInputSetRequest']=obj_schema({
  'name':s_nstr,
  'values':s_nobj,
 })
 components['AutodroidSubmitFeedbackRequest']=obj_schema({
  'run_id':s_nstr,
  'flow_id':s_nstr,
  'category':s_str,
  'rating':s_nint,
  'comment':s_str,
  'labels':s_str_arr,
  'context':s_nobj,
 },['category','comment'])
 components['AutodroidFeedbackSubmission']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_nstr,
  'run_id':s_nstr,
  'flow_id':s_nstr,
  'category':s_str,
  'rating':s_nint,
  'comment':s_str,
  'labels':s_str_arr,
  'untrusted_client_labels':s_bool,
  'context':s_obj,
  'redacted_fields':s_str_arr,
  'created_at':s_str,
 },['id','category','comment','labels','untrusted_client_labels','context','redacted_fields','created_at'])

 # Flows, steps, planner, recording
 components['AutodroidFlowInputSpec']=obj_schema({
  'id':s_nstr,
  'flow_id':s_nstr,
  'input_key':s_str,
  'input_type':s_str,
  'is_required':s_bool,
  'is_secret':s_bool,
  'default_value':s_nobj,
  'branch_name':s_nstr,
  'description':s_nstr,
  'created_at':s_ndt,
  'updated_at':s_ndt,
 },['input_key'])
 components['AutodroidSharedStep']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_nstr,
  'slug':s_str,
  'name':s_str,
  'description':s_nstr,
  'package_name':s_nstr,
  'action_type':s_str,
  'selector':s_obj,
  'params':s_obj,
  'is_dangerous':s_bool,
  'created_at':s_dt,
  'updated_at':s_dt,
 },['id','slug','name','action_type','selector','params','is_dangerous','created_at','updated_at'])
 components['AutodroidCreateSharedStepRequest']=obj_schema({
  'user_uuid_id':s_nstr,
  'slug':s_nstr,
  'name':s_str,
  'description':s_nstr,
  'package_name':s_nstr,
  'action_type':s_str,
  'selector':s_obj,
  'params':s_obj,
  'is_dangerous':s_bool,
 },['name','action_type'])
 components['AutodroidFlowStep']=obj_schema({
  'id':s_str,
  'flow_id':s_str,
  'step_order':s_int,
  'name':s_str,
  'shared_step_id':s_nstr,
  'child_flow_id':s_nstr,
  'action_type':s_str,
  'selector':s_obj,
  'params':s_obj,
  'expected_screen_id':s_nstr,
  'timeout_ms':s_int,
  'max_retries':s_int,
  'is_dangerous':s_bool,
  'repeatable':s_bool,
  'created_at':s_dt,
  'updated_at':s_dt,
 },['id','flow_id','step_order','name','action_type','selector','params','timeout_ms','max_retries','is_dangerous','repeatable','created_at','updated_at'])
 components['AutodroidCreateFlowStepRequest']=obj_schema({
  'step_order':s_nint,
  'name':s_str,
  'shared_step_id':s_nstr,
  'child_flow_id':s_nstr,
  'action_type':s_str,
  'selector':s_obj,
  'params':s_obj,
  'expected_screen_id':s_nstr,
  'timeout_ms':s_int,
  'max_retries':s_int,
  'is_dangerous':s_bool,
  'repeatable':s_bool,
 },['name','action_type'])
 components['AutodroidSavedFlow']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_nstr,
  'slug':s_str,
  'name':s_str,
  'description':s_nstr,
  'package_name':s_str,
  'version':s_int,
  'is_active':s_bool,
  'allow_dangerous_actions':s_bool,
  'config':s_obj,
  'steps':{'type':'array','items':sref('AutodroidFlowStep')},
  'inputs':{'type':'array','items':sref('AutodroidFlowInputSpec')},
  'created_at':s_dt,
  'updated_at':s_dt,
 },['id','slug','name','package_name','version','is_active','allow_dangerous_actions','config','steps','inputs','created_at','updated_at'])
 components['AutodroidCreateFlowRequest']=obj_schema({
  'user_uuid_id':s_nstr,
  'slug':s_nstr,
  'name':s_str,
  'description':s_nstr,
  'package_name':s_str,
  'allow_dangerous_actions':s_bool,
  'config':s_obj,
  'steps':{'type':'array','items':sref('AutodroidCreateFlowStepRequest')},
  'inputs':{'type':'array','items':sref('AutodroidFlowInputSpec')},
 },['name','package_name'])
 components['AutodroidUpdateFlowRequest']=obj_schema({
  'name':s_nstr,
  'description':s_nstr,
  'package_name':s_nstr,
  'is_active':nullable(s_bool),
  'allow_dangerous_actions':nullable(s_bool),
  'config':s_nobj,
  'steps':nullable({'type':'array','items':sref('AutodroidCreateFlowStepRequest')}),
  'inputs':nullable({'type':'array','items':sref('AutodroidFlowInputSpec')}),
 })
 components['AutodroidSimulatedStepOutcome']=obj_schema({
  'action_type':s_nstr,
  'package_name':s_nstr,
  'delay_ms':s_int,
  'command_failed':s_bool,
  'error_message':s_nstr,
  'observed_screen':nullable(sref('AutodroidScreenSnapshot')),
  'observed_screen_id':s_nstr,
  'recovery_ms':s_int,
 })
 components['AutodroidComposeFlowItem']=obj_schema({
  'flow_id':s_str,
  'inputs':s_obj,
  'active_branches':nullable(s_str_arr),
 },['flow_id'])
 components['AutodroidComposeRunRequest']=obj_schema({
  'device_id':s_str,
  'run_id':s_nstr,
  'user_uuid_id':s_nstr,
  'flows':{'type':'array','items':sref('AutodroidComposeFlowItem')},
  'shared_inputs':s_obj,
  'stop_on_failure':s_bool,
  'app_version':s_nstr,
  'android_version':s_nstr,
  'step_simulations':{'type':'array','items':sref('AutodroidSimulatedStepOutcome')},
 },['device_id','flows'])
 components['AutodroidComposeChildPlan']=obj_schema({
  'order':s_int,
  'flow_id':s_str,
  'flow_name':s_str,
  'package_name':s_str,
  'requires_app_switch':s_bool,
  'step_count':s_int,
  'validated_inputs':s_obj,
 },['order','flow_id','flow_name','package_name','requires_app_switch','step_count','validated_inputs'])
 components['AutodroidComposeRunPlan']=obj_schema({
  'run_id':s_str,
  'device_id':s_str,
  'child_flows':{'type':'array','items':sref('AutodroidComposeChildPlan')},
  'total_steps':s_int,
  'app_switches':s_int,
 },['run_id','device_id','child_flows','total_steps','app_switches'])
 components['AutodroidExecuteFlowRequest']=obj_schema({
  'device_id':s_str,
  'run_id':s_nstr,
  'user_uuid_id':s_nstr,
  'inputs':s_obj,
  'active_branches':nullable(s_str_arr),
  'app_version':s_nstr,
  'android_version':s_nstr,
  'step_simulations':{'type':'array','items':sref('AutodroidSimulatedStepOutcome')},
 },['device_id'])
 components['AutodroidExecutedStepOutcome']=obj_schema({
  'step_order':s_int,
  'child_flow_id':s_nstr,
  'package_name':s_str,
  'step_name':s_str,
  'action_type':s_str,
  'status':s_str,
  'outcome_kind':{'type':'string','enum':['command_sent','confirmed_arrival','wrong_screen','unknown']},
  'screen_id':s_nstr,
  'duration_ms':s_int,
  'wait_elapsed_ms':s_int,
  'observation_id':s_nstr,
  'error_code':s_nstr,
  'error_message':s_nstr,
 },['step_order','package_name','step_name','action_type','status','outcome_kind','duration_ms','wait_elapsed_ms'])
 components['AutodroidSingleRequestExecutionResult']=obj_schema({
  'run_id':s_str,
  'device_id':s_str,
  'status':s_str,
  'planner_version':s_nstr,
  'scorer_version':s_nstr,
  'current_app_package':s_nstr,
  'current_child_flow_id':s_nstr,
  'current_step_order':s_nint,
  'completed_steps':{'type':'array','items':sref('AutodroidExecutedStepOutcome')},
  'failed_step':nullable(sref('AutodroidExecutedStepOutcome')),
  'total_duration_ms':s_int,
  'error_code':s_nstr,
  'error_message':s_nstr,
 },['run_id','device_id','status','completed_steps','total_duration_ms'])
 components['AutodroidRecordedScreen']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_nstr,
  'package_name':s_str,
  'activity_name':s_nstr,
  'fingerprint':s_str,
  'structural_signature':s_str,
  'title':s_nstr,
  'hierarchy_xml':s_nstr,
  'elements':{'type':'array','items':sref('AutodroidScreenElement')},
  'metadata':s_obj,
  'app_version':s_nstr,
  'android_version':s_nstr,
  'device_id':s_nstr,
  'first_seen_at':s_dt,
  'last_seen_at':s_dt,
 },['id','package_name','fingerprint','structural_signature','elements','metadata','first_seen_at','last_seen_at'])
 components['AutodroidRecordedTransition']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_nstr,
  'package_name':s_str,
  'from_screen_id':s_str,
  'to_screen_id':s_str,
  'action_type':s_str,
  'selector':s_obj,
  'is_dangerous':s_bool,
  'repeatable':s_bool,
  'is_relaunch':s_bool,
  'success_count':s_int,
  'failure_count':s_int,
  'unknown_count':s_int,
  'wrong_screen_count':s_int,
  'avg_duration_ms':s_int,
  'ewma_duration_ms':s_num,
  'recovery_ms_avg':s_num,
  'last_app_version':s_nstr,
  'last_android_version':s_nstr,
  'last_device_id':s_nstr,
  'last_outcome_kind':nullable({'type':'string','enum':['command_sent','confirmed_arrival','wrong_screen','unknown']}),
  'last_used_at':s_ndt,
  'created_at':s_dt,
  'updated_at':s_dt,
 },['id','package_name','from_screen_id','to_screen_id','action_type','selector','is_dangerous','repeatable','is_relaunch','success_count','failure_count','unknown_count','wrong_screen_count','avg_duration_ms','ewma_duration_ms','recovery_ms_avg','created_at','updated_at'])
 components['AutodroidActionObservation']=obj_schema({
  'id':s_str,
  'user_uuid_id':s_nstr,
  'run_id':s_nstr,
  'device_id':s_nstr,
  'package_name':s_str,
  'app_version':s_nstr,
  'android_version':s_nstr,
  'from_screen_id':s_nstr,
  'to_screen_id':s_nstr,
  'expected_screen_id':s_nstr,
  'transition_id':s_nstr,
  'from_fingerprint':s_nstr,
  'to_fingerprint':s_nstr,
  'action_type':s_str,
  'selector':s_obj,
  'action_payload':s_obj,
  'outcome_kind':{'type':'string','enum':['command_sent','confirmed_arrival','wrong_screen','unknown']},
  'duration_ms':s_int,
  'recovery_ms':s_int,
  'repeatable':s_bool,
  'is_dangerous':s_bool,
  'context':s_obj,
  'observed_at':s_dt,
  'created_at':s_dt,
 },['id','package_name','action_type','selector','action_payload','outcome_kind','duration_ms','recovery_ms','repeatable','is_dangerous','context','observed_at','created_at'])
 components['AutodroidRoutePlanRequest']=obj_schema({
  'package_name':s_str,
  'current_screen_id':s_str,
  'destination_screen_id':s_str,
  'app_version':s_nstr,
  'android_version':s_nstr,
  'device_id':s_nstr,
  'allow_dangerous_actions':s_bool,
  'allow_relaunch':s_bool,
  'app_entry_screen_id':s_nstr,
  'relaunch_startup_ms':nullable(s_num),
  'max_alternatives':s_nint,
  'candidate_limit':s_nint,
  'now':s_ndt,
 },['package_name','current_screen_id','destination_screen_id'])
 components['AutodroidPlannedStep']=obj_schema({
  'transition_id':s_str,
  'from_screen_id':s_str,
  'to_screen_id':s_str,
  'action_type':s_str,
  'selector':s_obj,
  'is_relaunch':s_bool,
  'repeatable':s_bool,
  'is_dangerous':s_bool,
  'auto_retry_allowed':s_bool,
  'estimated_cost_ms':s_num,
  'expected_attempt_ms':s_num,
  'recovery_ms':s_num,
  'success_probability':s_num,
  'failure_probability':s_num,
  'effective_samples':s_num,
  'version_matched':s_bool,
  'reason':s_str,
 },['transition_id','from_screen_id','to_screen_id','action_type','selector','is_relaunch','repeatable','is_dangerous','auto_retry_allowed','estimated_cost_ms','expected_attempt_ms','recovery_ms','success_probability','failure_probability','effective_samples','version_matched','reason'])
 components['AutodroidRouteAlternative']=obj_schema({
  'steps':{'type':'array','items':sref('AutodroidPlannedStep')},
  'estimated_cost_ms':s_num,
  'total_steps':s_int,
  'reason':s_str,
 },['steps','estimated_cost_ms','total_steps','reason'])
 components['AutodroidRoutePlanResult']=obj_schema({
  'planner_version':s_str,
  'scorer_version':s_str,
  'package_name':s_str,
  'current_screen_id':s_str,
  'destination_screen_id':s_str,
  'selected_steps':{'type':'array','items':sref('AutodroidPlannedStep')},
  'estimated_cost_ms':s_num,
  'reason':s_str,
  'alternatives':{'type':'array','items':sref('AutodroidRouteAlternative')},
  'evaluated_candidates':s_int,
  'truncated_candidates':s_int,
 },['planner_version','scorer_version','package_name','current_screen_id','destination_screen_id','selected_steps','estimated_cost_ms','reason','alternatives','evaluated_candidates','truncated_candidates'])
 components['AutodroidNavigateRouteRequest']=obj_schema({
  'device_id':s_str,
  'run_id':s_nstr,
  'user_uuid_id':s_nstr,
  'package_name':s_str,
  'current_screen_id':s_str,
  'destination_screen_id':s_str,
  'app_version':s_nstr,
  'android_version':s_nstr,
  'allow_dangerous_actions':s_bool,
  'allow_relaunch':s_bool,
  'timeout_ms_per_step':s_nint,
  'step_simulations':{'type':'array','items':sref('AutodroidSimulatedStepOutcome')},
 },['device_id','package_name','current_screen_id','destination_screen_id'])
 components['AutodroidBenchmarkTaskSpec']=obj_schema({
  'name':s_str,
  'request':sref('AutodroidRoutePlanRequest'),
  'transitions':{'type':'array','items':sref('AutodroidRecordedTransition')},
  'observations':{'type':'array','items':sref('AutodroidActionObservation')},
  'trials':s_int,
 },['name','request','transitions','trials'])
 components['AutodroidBenchmarkRequest']=obj_schema({
  'seed':s_nint,
  'tasks':{'type':'array','items':sref('AutodroidBenchmarkTaskSpec')},
 })
 components['AutodroidBenchmarkPlannerMetrics']=obj_schema({
  'planner_version':s_str,
  'scorer_version':s_str,
  'total_trials':s_int,
  'confirmed_arrivals':s_int,
  'confirmed_arrival_rate':s_num,
  'median_time_ms':s_num,
  'p95_time_ms':s_num,
  'mean_action_count':s_num,
 },['planner_version','scorer_version','total_trials','confirmed_arrivals','confirmed_arrival_rate','median_time_ms','p95_time_ms','mean_action_count'])
 components['AutodroidBenchmarkComparisonResult']=obj_schema({
  'seed':s_int,
  'fewest_steps':sref('AutodroidBenchmarkPlannerMetrics'),
  'weighted_dijkstra':sref('AutodroidBenchmarkPlannerMetrics'),
  'weighted_wins_on_median_ms':s_bool,
  'weighted_wins_on_p95_ms':s_bool,
 },['seed','fewest_steps','weighted_dijkstra','weighted_wins_on_median_ms','weighted_wins_on_p95_ms'])
 components['AutodroidDeleteItemResponse']=obj_schema({
  'id':s_str,
  'deleted':s_bool,
 },['id','deleted'])

 # Engine bearer heartbeat/result schemas
 components['AutodroidCloudDeviceReport']=obj_schema({
  'device_id':s_str,
  'serial':s_str,
  'display_name':s_str,
  'state':s_str,
  'is_active':s_bool,
  'transport_summary':s_obj,
  'last_seen_at':s_nstr,
 },['device_id','serial','display_name','state','is_active'])
 components['AutodroidCloudDeviceGroupReport']=obj_schema({
  'group_id':s_str,
  'name':s_str,
  'description':s_nstr,
  'member_device_ids':s_str_arr,
  'is_active':s_bool,
 },['group_id','name'])
 components['AutodroidCloudRunReport']=obj_schema({
  'run_id':s_str,
  'flow_id':s_nstr,
  'device_id':s_nstr,
  'status':s_str,
  'progress_percent':s_int,
  'summary':s_obj,
  'started_at':s_nstr,
  'finished_at':s_nstr,
 },['run_id','status'])
 components['AutodroidCloudDecisionReport']=obj_schema({
  'decision_id':s_str,
  'run_id':s_str,
  'decision_type':s_str,
  'prompt':s_str,
  'options':s_obj_arr,
  'status':s_str,
  'selected_option':s_nstr,
  'resolved_at':s_nstr,
 },['decision_id','run_id','decision_type','prompt','status'])
 components['AutodroidCloudStatsReport']=obj_schema({
  'cpu_percent':s_num,
  'memory_used_mb':s_int,
  'memory_total_mb':s_int,
  'active_devices':s_int,
  'online_devices':s_int,
  'queued_runs':s_int,
  'running_runs':s_int,
  'metrics':s_obj,
 },['cpu_percent','memory_used_mb','memory_total_mb','active_devices','online_devices','queued_runs','running_runs'])
 components['AutodroidCloudHeartbeatRequest']=obj_schema({
  'hostname':s_nstr,
  'engine_version':s_nstr,
  'capabilities':s_nobj,
  'queue_paused':nullable(s_bool),
  'allocation_policy':s_nobj,
  'devices':nullable({'type':'array','items':sref('AutodroidCloudDeviceReport')}),
  'device_groups':nullable({'type':'array','items':sref('AutodroidCloudDeviceGroupReport')}),
  'runs':nullable({'type':'array','items':sref('AutodroidCloudRunReport')}),
  'decisions':nullable({'type':'array','items':sref('AutodroidCloudDecisionReport')}),
  'stats':nullable(sref('AutodroidCloudStatsReport')),
 })
 components['AutodroidHeartbeatResponseData']=obj_schema({
  'engine_id':s_str,
  'status':s_str,
  'server_time':s_str,
  'commands':{'type':'array','items':sref('AutodroidCloudCommandView')},
 },['engine_id','status','server_time','commands'])
 components['AutodroidCommandResultRequest']=obj_schema({
  'status':s_str,
  'result':s_nobj,
  'error_code':s_nstr,
  'error_message':s_nstr,
 },['status'])

 err_ref=sref('AutodroidErrorEnvelope')
 def json_resp(desc,schema):
  return {'description':desc,'content':{'application/json':{'schema':schema}}}
 def body_ref(schema_name, required=True):
  return {'required':required,'content':{'application/json':{'schema':sref(schema_name)}}}
 def owner_responses(data_schema, status='200', ok_desc='Successful AutoDroid response.', conflict=False, conflict_desc='Conflict: engine_disconnected or resource state conflict.'):
  res={
   status:json_resp(ok_desc,envelope(data_schema)),
   '401':json_resp('Authentication required. Provide a valid Asodya session cookie.',err_ref),
   '403':json_resp('Caller does not own this engine or CSRF validation failed.',err_ref),
   '404':json_resp('Requested resource was not found.',err_ref),
   '422':json_resp('Request validation failed.',err_ref),
  }
  if conflict:
   res['409']=json_resp(conflict_desc,err_ref)
  return res
 def engine_responses(data_schema, ok_desc='Engine transport request accepted.', conflict=False):
  res={
   '200':json_resp(ok_desc,envelope(data_schema)),
   '401':json_resp('Missing, invalid, or revoked engine bearer token.',err_ref),
   '404':json_resp('Engine or command was not found.',err_ref),
   '422':json_resp('Request validation failed.',err_ref),
  }
  if conflict:
   res['409']=json_resp('Conflict: engine_disconnected or command already resolved.',err_ref)
  return res
 def arr(schema_name):
  return {'type':'array','items':sref(schema_name)}

 base_src='autodroid/lib/presentation/api/mod.rs'
 gw_src='api_for_apps/src/presentation/autodroid.rs'

 operation('autodroid','/health','get','Check AutoDroid cloud health','Read-only liveness check for the AutoDroid v2 cloud service. Returns a structured JSON envelope.',[],None,{
  '200':json_resp('AutoDroid cloud is healthy.',envelope(sref('AutodroidHealthData'),'health_ok')),
 },base_src)
 operation('autodroid','/ready','get','Check AutoDroid cloud readiness','Read-only readiness check verifying AutoDroid cloud storage backends. Returns HTTP 503 when storage is unavailable.',[],None,{
  '200':json_resp('AutoDroid cloud storage is ready.',envelope(sref('AutodroidReadyData'),'service_ready')),
  '503':json_resp('AutoDroid cloud storage is not ready.',err_ref),
 },base_src)
 operation('autodroid','/version','get','Read running AutoDroid cloud version','Read-only running version and ICT (UTC+07:00) deployment timestamp without querying the database.',[],None,{
  '200':json_resp('AutoDroid cloud version retrieved.',envelope(sref('AutodroidVersionData'),'version_retrieved')),
 },base_src)
 operation('autodroid','/logs/stream','get','Stream AutoDroid cloud logs','Administrator-only Server-Sent Events stream proxied from the AutoDroid v2 cloud service. Requires administrator access and rechecks authorization periodically.',[{'name':'limit','in':'query','required':False,'schema':{'type':'integer','minimum':0,'maximum':256},'description':'Optional replay line count (default 50, max 256).'}],None,{
  '200':{'description':'Live SSE log stream.','content':{'text/event-stream':{'schema':{'type':'string'},'example':'event: log\ndata: {"timestamp":"2026-12-19T14:00:00Z","level":"INFO","app":"autodroid","module":"cloud","message":"ready"}\n\n'}}},
  '403':json_resp('Administrator access required.',err_ref),
  '422':json_resp('Invalid limit parameter; expected integer between 0 and 256.',err_ref),
  '503':json_resp('Log source unavailable.',err_ref),
 },base_src)

 owner_routes=[
  ('post','/engines/enroll','Enroll an AutoDroid engine','Enroll a local AutoDroid engine under the authenticated Asodya account and issue engine transport credentials.',[],body_ref('AutodroidEnrollEngineRequest'),'201','Engine enrolled.',sref('AutodroidEnrollEngineResponse'),False,None),
  ('get','/engines','List owned engines','List AutoDroid engines enrolled under the authenticated Asodya account.',[],None,'200','Owned engines retrieved.',arr('AutodroidCloudEngineView'),False,None),
  ('get','/engines/{engine_id}','Get owned engine details','Read status and metadata for an AutoDroid engine owned by the authenticated account.',[],None,'200','Engine details retrieved.',sref('AutodroidCloudEngineView'),False,None),
  ('delete','/engines/{engine_id}','Revoke and delete owned engine','Revoke an enrolled AutoDroid engine and remove its binding from the authenticated account.',[],None,'200','Engine deleted.',sref('AutodroidDeleteEngineResponse'),False,None),
  ('post','/engines/{engine_id}/disconnect','Request engine disconnect','Disconnect an enrolled AutoDroid engine owned by the authenticated account.',[],None,'200','Engine disconnect requested.',sref('AutodroidCloudEngineView'),False,None),
  ('get','/engines/{engine_id}/stats','Get engine statistics','Read execution and device summary statistics for an owned AutoDroid engine.',[],None,'200','Engine statistics retrieved.',sref('AutodroidCloudEngineStatsView'),False,None),
  ('get','/engines/{engine_id}/devices','List engine devices','List Android devices reported by an owned AutoDroid engine.',[],None,'200','Engine devices retrieved.',arr('AutodroidCloudEngineDeviceView'),False,None),
  ('put','/engines/{engine_id}/allocation-policy','Update device allocation policy','Replace the device allocation policy used when dispatching runs on an owned AutoDroid engine.',[],body_ref('AutodroidUpdateAllocationPolicyRequest'),'200','Allocation policy updated.',sref('AutodroidAllocationPolicyUpdateResponse'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/device-groups','List device groups','List device groups defined for an owned AutoDroid engine.',[],None,'200','Device groups retrieved.',arr('AutodroidCloudDeviceGroupView'),False,None),
  ('post','/engines/{engine_id}/device-groups','Create device group','Create a device group on an owned AutoDroid engine.',[],body_ref('AutodroidCreateDeviceGroupRequest'),'201','Device group created.',sref('AutodroidDeviceGroupMutationResponse'),True,'Conflict: engine_disconnected or duplicate group.'),
  ('patch','/engines/{engine_id}/device-groups/{group_id}','Update device group','Update name, nullable description, or active flag for a device group on an owned AutoDroid engine.',[],body_ref('AutodroidUpdateDeviceGroupRequest'),'200','Device group updated.',sref('AutodroidDeviceGroupMutationResponse'),True,'Conflict: engine_disconnected.'),
  ('delete','/engines/{engine_id}/device-groups/{group_id}','Delete device group','Delete a device group on an owned AutoDroid engine.',[],None,'200','Device group deleted.',sref('AutodroidDeviceGroupDeleteResponse'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/device-groups/{group_id}/members/{device_id}','Add device group member','Assign a device to a device group on an owned AutoDroid engine.',[],None,'200','Device added to group.',sref('AutodroidDeviceGroupMutationResponse'),True,'Conflict: engine_disconnected.'),
  ('delete','/engines/{engine_id}/device-groups/{group_id}/members/{device_id}','Remove device group member','Remove a device from a device group on an owned AutoDroid engine.',[],None,'200','Device removed from group.',sref('AutodroidDeviceGroupMutationResponse'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/runs','List engine runs','List automation runs queued or executed by an owned AutoDroid engine.',[],None,'200','Engine runs retrieved.',arr('AutodroidCloudEngineRunView'),False,None),
  ('post','/engines/{engine_id}/runs','Create engine run','Queue a new automation run on an owned AutoDroid engine.',[],body_ref('AutodroidCreateRunRequest'),'201','Engine run created.',sref('AutodroidRunCreatedResponse'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/runs/{run_id}','Get engine run details','Read status, progress, and events for an automation run on an owned AutoDroid engine.',[],None,'200','Engine run retrieved.',sref('AutodroidCloudEngineRunView'),False,None),
  ('post','/engines/{engine_id}/runs/{run_id}/pause','Pause engine run','Pause an active automation run on an owned AutoDroid engine.',[],body_ref('AutodroidPauseRunRequest',False),'200','Run pause requested.',sref('AutodroidRunControlResponse'),True,'Conflict: engine_disconnected or invalid run state.'),
  ('post','/engines/{engine_id}/runs/{run_id}/resume','Resume engine run','Resume a paused automation run on an owned AutoDroid engine.',[],body_ref('AutodroidResumeRunRequest',False),'200','Run resume requested.',sref('AutodroidRunControlResponse'),True,'Conflict: engine_disconnected or invalid run state.'),
  ('post','/engines/{engine_id}/runs/{run_id}/cancel','Cancel engine run','Cancel a queued or running automation run on an owned AutoDroid engine.',[],body_ref('AutodroidCancelRunRequest',False),'200','Run cancellation requested.',sref('AutodroidRunControlResponse'),True,'Conflict: engine_disconnected or invalid run state.'),
  ('post','/engines/{engine_id}/runs/{run_id}/force-stop','Force-stop engine run','Immediately force-stop an automation run on an owned AutoDroid engine.',[],None,'200','Run force-stop requested.',sref('AutodroidRunControlResponse'),True,'Conflict: engine_disconnected or invalid run state.'),
  ('post','/engines/{engine_id}/queue/stop','Stop engine queue','Stop dispatching queued runs on an owned AutoDroid engine.',[],body_ref('AutodroidQueueStopRequest',False),'200','Engine queue stop requested.',sref('AutodroidQueueControlResponse'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/queue/resume','Resume engine queue','Resume dispatching queued runs on an owned AutoDroid engine.',[],None,'200','Engine queue resume requested.',sref('AutodroidQueueControlResponse'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/decisions','List engine decisions','List human-in-the-loop decisions for an owned AutoDroid engine, optionally filtered by status.',[{'name':'status','in':'query','required':False,'schema':{'type':'string','enum':['pending','resolved','expired','cancelled']},'description':'Optional decision status filter.'}],None,'200','Engine decisions retrieved.',arr('AutodroidCloudEngineDecisionView'),False,None),
  ('post','/engines/{engine_id}/runs/{run_id}/decisions/{decision_id}/answer','Answer pending decision','Submit an owner answer for a pending decision on an owned AutoDroid engine run.',[],body_ref('AutodroidAnswerDecisionRequest'),'200','Decision answer recorded.',sref('AutodroidDecisionAnsweredResponse'),True,'Conflict: decision_already_resolved or engine_disconnected.'),
  # Track C cross-network routes: Devices and Emulators
  ('post','/engines/{engine_id}/devices/discover','Discover devices on engine','Trigger USB/Wi-Fi/emulator device discovery on an owned AutoDroid engine.',[],None,'200','Device discovery completed or queued.',sref('AutodroidDiscoverDevicesResult'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/devices/pair-wifi','Pair Wi-Fi ADB device','Pair a device over wireless debugging via an owned AutoDroid engine.',[],body_ref('AutodroidWifiPairRequest'),'200','Wi-Fi pairing completed or queued.',sref('AutodroidPairWifiResponse'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/devices/connect-wifi','Connect Wi-Fi ADB device','Connect to a paired device over wireless debugging via an owned AutoDroid engine.',[],body_ref('AutodroidWifiConnectRequest'),'200','Wi-Fi connection completed or queued.',sref('AutodroidAdbConnectResult'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/devices/{device_id}/confirm-identity','Confirm device identity','Link a duplicate transport or mark a device as separate on an owned AutoDroid engine.',[],body_ref('AutodroidConfirmIdentityRequest'),'200','Device identity confirmation processed.',sref('AutodroidDevice'),True,'Conflict: engine_disconnected or identity conflict.'),
  ('post','/engines/{engine_id}/devices/{device_id}/actions','Execute device action','Execute an ADB action on a device connected to an owned AutoDroid engine.',[],body_ref('AutodroidDeviceActionRequest'),'200','Device action executed or queued.',sref('AutodroidDeviceActionResult'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/emulators','List emulators on engine','List available Android Virtual Devices and host capacity reported by an owned AutoDroid engine.',[],None,'200','Emulators retrieved.',sref('AutodroidEmulatorListResult'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/emulators/{avd}/start','Start emulator AVD','Start a named Android Virtual Device on an owned AutoDroid engine.',[],None,'200','Emulator start completed or queued.',sref('AutodroidEmulatorStartResult'),True,'Conflict: engine_disconnected or capacity limit reached.'),
  ('post','/engines/{engine_id}/emulators/{avd}/stop','Stop emulator AVD','Stop a running Android Virtual Device on an owned AutoDroid engine.',[],None,'200','Emulator stop completed or queued.',sref('AutodroidEmulatorStopResult'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/host/capacity','Get engine host capacity','Read CPU, memory, and running emulator capacity for an owned AutoDroid engine host.',[],None,'200','Host capacity retrieved.',sref('AutodroidHostCapacity'),True,'Conflict: engine_disconnected.'),
  # Track C cross-network routes: Flows and Steps
  ('get','/engines/{engine_id}/flows','List saved flows','List saved automation flows on an owned AutoDroid engine.',[{'name':'app_package','in':'query','required':False,'schema':s_str},{'name':'q','in':'query','required':False,'schema':s_str}],None,'200','Saved flows retrieved.',arr('AutodroidSavedFlow'),False,None),
  ('post','/engines/{engine_id}/flows','Create saved flow','Create a saved automation flow on an owned AutoDroid engine.',[],body_ref('AutodroidCreateFlowRequest'),'201','Saved flow created.',sref('AutodroidSavedFlow'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/flows/{flow_id}','Get saved flow','Read a saved automation flow definition from an owned AutoDroid engine.',[],None,'200','Saved flow retrieved.',sref('AutodroidSavedFlow'),False,None),
  ('patch','/engines/{engine_id}/flows/{flow_id}','Update saved flow','Update a saved automation flow on an owned AutoDroid engine.',[],body_ref('AutodroidUpdateFlowRequest'),'200','Saved flow updated.',sref('AutodroidSavedFlow'),True,'Conflict: engine_disconnected.'),
  ('delete','/engines/{engine_id}/flows/{flow_id}','Delete saved flow','Delete a saved automation flow from an owned AutoDroid engine.',[],None,'200','Saved flow deleted.',sref('AutodroidDeleteItemResponse'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/flows/{flow_id}/execute','Execute saved flow','Execute a saved flow directly on a device managed by an owned AutoDroid engine.',[],body_ref('AutodroidExecuteFlowRequest'),'200','Flow execution completed or queued.',sref('AutodroidSingleRequestExecutionResult'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/flows/compose/plan','Plan composed flow run','Validate and plan a multi-flow composition run on an owned AutoDroid engine.',[],body_ref('AutodroidComposeRunRequest'),'200','Composed flow plan created.',sref('AutodroidComposeRunPlan'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/flows/execute','Execute composed flows','Execute a composed multi-flow sequence on an owned AutoDroid engine.',[],body_ref('AutodroidComposeRunRequest'),'200','Composed flow execution completed or queued.',sref('AutodroidSingleRequestExecutionResult'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/steps','List shared steps','List reusable shared steps on an owned AutoDroid engine.',[{'name':'app_package','in':'query','required':False,'schema':s_str},{'name':'q','in':'query','required':False,'schema':s_str}],None,'200','Shared steps retrieved.',arr('AutodroidSharedStep'),False,None),
  ('post','/engines/{engine_id}/steps','Create shared step','Create a reusable shared step on an owned AutoDroid engine.',[],body_ref('AutodroidCreateSharedStepRequest'),'201','Shared step created.',sref('AutodroidSharedStep'),True,'Conflict: engine_disconnected.'),
  ('delete','/engines/{engine_id}/steps/{step_id}','Delete shared step','Delete a reusable shared step on an owned AutoDroid engine.',[],None,'200','Shared step deleted.',sref('AutodroidDeleteItemResponse'),True,'Conflict: engine_disconnected.'),
  # Track C cross-network routes: Planner and Recording
  ('post','/engines/{engine_id}/routes/plan','Plan navigation route','Compute the lowest-cost screen transition route on an owned AutoDroid engine.',[],body_ref('AutodroidRoutePlanRequest'),'200','Route plan computed.',sref('AutodroidRoutePlanResult'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/routes/navigate','Navigate planned route','Plan and execute navigation between two screens on an owned AutoDroid engine.',[],body_ref('AutodroidNavigateRouteRequest'),'200','Route navigation completed or queued.',sref('AutodroidSingleRequestExecutionResult'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/routes/benchmark','Benchmark route planner','Compare fewest-steps and weighted Dijkstra route planners on an owned AutoDroid engine.',[],body_ref('AutodroidBenchmarkRequest'),'200','Route planner benchmark completed.',sref('AutodroidBenchmarkComparisonResult'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/screens','List recorded screens','List recorded app screens stored by an owned AutoDroid engine.',[{'name':'package_name','in':'query','required':False,'schema':s_str}],None,'200','Recorded screens retrieved.',arr('AutodroidRecordedScreen'),False,None),
  ('get','/engines/{engine_id}/transitions','List recorded transitions','List recorded screen transitions stored by an owned AutoDroid engine.',[{'name':'package_name','in':'query','required':False,'schema':s_str},{'name':'from_screen_id','in':'query','required':False,'schema':s_str}],None,'200','Recorded transitions retrieved.',arr('AutodroidRecordedTransition'),False,None),
  ('get','/engines/{engine_id}/observations','List action observations','List recorded action observations from an owned AutoDroid engine.',[{'name':'package_name','in':'query','required':False,'schema':s_str},{'name':'transition_id','in':'query','required':False,'schema':s_str},{'name':'limit','in':'query','required':False,'schema':{'type':'integer','minimum':1,'maximum':500}}],None,'200','Action observations retrieved.',arr('AutodroidActionObservation'),False,None),
  # Track C cross-network routes: Runs, Queue, Input Sets, Feedback, Commands
  ('get','/engines/{engine_id}/runs/{run_id}/progress','Get run progress','Read aggregated step progress and active pause notice for an automation run.',[],None,'200','Run progress retrieved.',sref('AutodroidRunProgress'),False,None),
  ('get','/engines/{engine_id}/runs/{run_id}/steps','List run steps','List step execution records for an automation run.',[],None,'200','Run steps retrieved.',arr('AutodroidRunStep'),False,None),
  ('get','/engines/{engine_id}/runs/{run_id}/events','List run events','List timeline events emitted for an automation run.',[],None,'200','Run events retrieved.',arr('AutodroidRunEvent'),False,None),
  ('patch','/engines/{engine_id}/runs/{run_id}/priority','Update run priority','Update scheduling priority for a queued run on an owned AutoDroid engine.',[],body_ref('AutodroidReprioritizeRequest'),'200','Run priority updated.',sref('AutodroidRunControlResponse'),True,'Conflict: engine_disconnected or invalid run state.'),
  ('post','/engines/{engine_id}/runs/{run_id}/sign-in','Confirm run sign-in completed','Confirm owner sign-in and resume a run waiting for authentication.',[],body_ref('AutodroidResumeRunRequest',False),'200','Run sign-in confirmation queued.',sref('AutodroidRunControlResponse'),True,'Conflict: engine_disconnected or invalid run state.'),
  ('patch','/engines/{engine_id}/queue/settings','Update queue settings','Update default decision wait settings on an owned AutoDroid engine queue.',[],body_ref('AutodroidUpdateQueueSettingsRequest'),'200','Queue settings updated.',sref('AutodroidQueueControlState'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/input-sets','List input sets','List reusable flow input sets on an owned AutoDroid engine.',[{'name':'flow_id','in':'query','required':False,'schema':s_str}],None,'200','Input sets retrieved.',arr('AutodroidInputSet'),False,None),
  ('post','/engines/{engine_id}/input-sets','Create input set','Create a reusable flow input set on an owned AutoDroid engine.',[],body_ref('AutodroidCreateInputSetRequest'),'201','Input set created.',sref('AutodroidInputSet'),True,'Conflict: engine_disconnected.'),
  ('patch','/engines/{engine_id}/input-sets/{input_set_id}','Update input set','Update a reusable flow input set on an owned AutoDroid engine.',[],body_ref('AutodroidUpdateInputSetRequest'),'200','Input set updated.',sref('AutodroidInputSet'),True,'Conflict: engine_disconnected.'),
  ('delete','/engines/{engine_id}/input-sets/{input_set_id}','Delete input set','Delete a reusable flow input set on an owned AutoDroid engine.',[],None,'200','Input set deleted.',sref('AutodroidDeleteItemResponse'),True,'Conflict: engine_disconnected.'),
  ('post','/engines/{engine_id}/feedback','Submit engine feedback','Submit feedback associated with a run or flow on an owned AutoDroid engine.',[],body_ref('AutodroidSubmitFeedbackRequest'),'201','Feedback submitted.',sref('AutodroidFeedbackSubmission'),True,'Conflict: engine_disconnected.'),
  ('get','/engines/{engine_id}/commands/{command_id}','Get dispatched command status','Read the status and result of a command dispatched to an owned AutoDroid engine.',[],None,'200','Command status retrieved.',sref('AutodroidCloudCommandView'),False,None),
 ]
 for method,path,summary,desc,params,body,ok_code,ok_desc,resp_schema,conflict,conflict_desc in owner_routes:
  operation('autodroid',path,method,summary,desc,params,body,owner_responses(resp_schema,ok_code,ok_desc,conflict,conflict_desc or 'Conflict: engine_disconnected.'),gw_src)
 operations['/apps/autodroid/v1/engines/enroll']['post']['x-local-engine-request-schema']=sref('AutodroidLocalCloudEnrollRequest')

 engine_routes=[
  ('post','/engines/{engine_id}/heartbeat','Send engine heartbeat','Report enrolled engine liveness, device inventory, and receive pending commands. Requires Authorization: Bearer <engine_token>; gateway strips client identity headers and forwards Authorization directly to autodroid-cloud.',body_ref('AutodroidCloudHeartbeatRequest',False),'Engine heartbeat accepted.',sref('AutodroidHeartbeatResponseData'),True),
  ('post','/engines/{engine_id}/commands/{command_id}/result','Submit command result','Submit execution result for a command dispatched to an enrolled engine. Requires Authorization: Bearer <engine_token>; gateway strips client identity headers and forwards Authorization directly to autodroid-cloud.',body_ref('AutodroidCommandResultRequest'),'Command result accepted.',sref('AutodroidCloudCommandView'),True),
  ('post','/engines/{engine_id}/disconnect','Notify engine disconnect','Notify AutoDroid cloud that an enrolled engine is disconnecting cleanly. Requires Authorization: Bearer <engine_token>; gateway strips client identity headers and forwards Authorization directly to autodroid-cloud.',body_ref('AutodroidEngineDisconnectRequest',False),'Engine disconnect recorded.',sref('AutodroidCloudEngineView'),False),
 ]
 for method,path,summary,desc,body,ok_desc,resp_schema,conflict in engine_routes:
  operation('autodroid',path,method,summary,desc,[],body,engine_responses(resp_schema,ok_desc,conflict),gw_src)
  full='/apps/autodroid/v1'+path
  op=operations[full][method]
  if path=='/engines/{engine_id}/disconnect':
   op['security']=[{'EngineBearer':[]},{'SessionCookie':[]}]
   op['x-access-level']='engine_or_session'
   op['description']=f"{summary}. This operation belongs to autodroid. Send requests through the Asodya gateway at the path shown here. Provide either Authorization: Bearer <engine_token> (engine-initiated disconnect) or an authenticated sid session cookie with CSRF header (owner-initiated disconnect).\n\n{desc}"
  else:
   op['security']=[{'EngineBearer':[]}]
   op['x-access-level']='engine'
   op['parameters']=[p for p in op['parameters'] if p.get('name')!='X-CSRF-Token']
   op['description']=f"{summary}. This operation belongs to autodroid. Send requests through the Asodya gateway at the path shown here. Provide a non-empty Authorization: Bearer <engine_token> header. The gateway strips forged identity headers and forwards Authorization directly to autodroid-cloud for verification.\n\n{desc}"
  op['x-codeSamples']=[{'lang':'Shell','label':'cURL','source':f"curl --request POST 'https://api.asodya.com{full}' \\\n  --header \"Authorization: Bearer <engine_token>\" \\\n  --header \"Content-Type: application/json\" \\\n  --data '{{}}'"}]

def resolve_app_repo(workspace,app,source_name):
 direct=workspace/source_name
 if direct.exists():return direct
 grouped=workspace/app/source_name
 if grouped.exists():return grouped
 return direct


def rust_tasks(repo):
 routes_file=repo/'src/presentation/api/mod.rs'
 if not routes_file.exists():return
 def sref(name):
  return {'$ref':'#/components/schemas/'+name}
 def nullable(sc):
  return {'anyOf':[sc,{'type':'null'}]}
 def envelope(data_schema, code_const=None):
  msg_props={
   'code':{'type':'string',**({'const':code_const} if code_const else {})},
   'text':{'type':'string'},
   'details':nullable({'type':'object','additionalProperties':True}),
  }
  return {
   'type':'object',
   'required':['message','data'],
   'properties':{
    'message':{'type':'object','required':['code','text'],'properties':msg_props},
    'data':data_schema,
   },
  }
 def obj_schema(props, required=None):
  out={'type':'object','properties':props}
  if required:out['required']=required
  return out
 s_str={'type':'string'}
 s_nstr=nullable(s_str)
 s_int={'type':'integer'}
 s_nint=nullable(s_int)
 s_bool={'type':'boolean'}
 components['TasksErrorEnvelope']=envelope({'type':'null'})
 components['TasksHealthData']=obj_schema({
  'status':{'type':'string','const':'ok'},
  'app_id':{'type':'string','const':'tasks'},
  'version':s_str,
 },['status','app_id','version'])
 components['TasksStoreCheckOutcome']=obj_schema({
  'configured':s_bool,
  'ready':s_bool,
  'status':s_str,
  'detail':s_str,
 },['configured','ready','status','detail'])
 components['TasksStoreChecks']=obj_schema({
  'postgres':sref('TasksStoreCheckOutcome'),
  'couchdb':sref('TasksStoreCheckOutcome'),
  'redis':sref('TasksStoreCheckOutcome'),
  'fsm':sref('TasksStoreCheckOutcome'),
 },['postgres','couchdb','redis','fsm'])
 components['TasksReadyData']=obj_schema({
  'status':s_str,
  'app_id':{'type':'string','const':'tasks'},
  'checks':sref('TasksStoreChecks'),
 },['status','app_id','checks'])
 components['TasksVersionData']=obj_schema({
  'app_id':{'type':'string','const':'tasks'},
  'version':s_str,
  'deployed_at':{'type':'string','format':'date-time','description':'Deployment timestamp formatted in ICT (UTC+07:00).'},
 },['app_id','version','deployed_at'])
 components['TasksPublicSubtaskView']=obj_schema({
  'title':s_str,
  'status':s_str,
  'is_completed':s_bool,
 },['title','status','is_completed'])
 components['TasksPublicTaskView']=obj_schema({
  'public_share_id':s_str,
  'title':s_str,
  'status':s_str,
  'updated_at':s_str,
  'due_date':s_nstr,
  'priority':s_nint,
  'workflow_flag_name':s_nstr,
  'tags':{'type':'array','items':s_str},
  'description':s_nstr,
  'subtasks':{'type':'array','items':sref('TasksPublicSubtaskView')},
 },['public_share_id','title','status','updated_at'])
 components['TasksPublicTaskPayload']=obj_schema({
  'public_task':sref('TasksPublicTaskView'),
 },['public_task'])
 components['TasksPayloadObject']={'type':'object','additionalProperties':True}
 err_ref=sref('TasksErrorEnvelope')
 def json_resp(desc,sc):
  return {'description':desc,'content':{'application/json':{'schema':sc}}}
 def standard_responses(method, path):
  ok_code='201' if method=='post' and not path.endswith(('/accept','/promote','/activate','/apply','/discard','/rotate','/revoke','/complete-occurrence')) else '200'
  resp={
   ok_code:json_resp('Successful Tasks response.',envelope(sref('TasksPayloadObject'))),
   '401':json_resp('Missing or invalid authentication credential.',err_ref),
   '403':json_resp('Caller lacks permission for this workspace or resource.',err_ref),
   '404':json_resp('Requested resource was not found.',err_ref),
   '409':json_resp('Conflict such as task revision mismatch or duplicate item.',err_ref),
   '422':json_resp('Input validation or payload schema guardrail failed.',err_ref),
  }
  return resp

 # Collect handler signatures from src/presentation/api/*.rs for query/body inference.
 handler_sigs={}
 struct_fields={}
 for f in sorted((repo/'src/presentation/api').glob('*.rs')):
  t=f.read_text()
  for m in re.finditer(r'pub\s+(?:async\s+)?fn\s+(\w+)\s*\((.*?)\)\s*->',t,re.S):
   handler_sigs[f"{f.stem}::{m.group(1)}"]=m.group(2)
  for m in re.finditer(r'pub\s+struct\s+(\w+)\s*\{(.*?)\n\}',t,re.S):
   fields=[]
   for line in m.group(2).splitlines():
    fm=re.match(r'\s*pub\s+(\w+)\s*:\s*([^,]+)',line)
    if fm:fields.append((fm.group(1),fm.group(2).strip()))
   struct_fields[m.group(1)]=fields

 def field_type_schema(raw):
  raw=raw.strip()
  if raw.startswith('Option<'):
   inner=raw[7:-1].strip()
   if inner.startswith('Option<'):inner=inner[7:-1].strip()
   return nullable(field_type_schema(inner))
  if raw.startswith('Vec<'):return {'type':'array','items':field_type_schema(raw[4:-1])}
  if raw in ('String','&str'):return s_str
  if raw in ('i32','i64','u32','u64','usize'):return s_int
  if raw in ('f32','f64'):return {'type':'number'}
  if raw=='bool':return s_bool
  return {'type':'object','additionalProperties':True}

 def struct_schema(name):
  fields=struct_fields.get(name,[])
  props={};req=[]
  for fname,ftype in fields:
   props[fname]=field_type_schema(ftype)
   if not ftype.startswith('Option<') and not ftype.startswith('Vec<'):req.append(fname)
  return obj_schema(props,req or None)

 text=routes_file.read_text()
 boundary=text.find('pub fn router(')
 if boundary<0:return
 router_body=text[boundary:]
 for match in re.finditer(r'\.route\(\s*"([^"]+)"\s*,',router_body):
  path=match.group(1)
  i=match.end();start=i;depth=1;quote=False
  while i<len(router_body) and depth:
   if router_body[i]=='"' and (i==0 or router_body[i-1]!='\\'):quote=not quote
   if not quote:
    if router_body[i]=='(':depth+=1
    elif router_body[i]==')':depth-=1
   i+=1
  expr=router_body[start:i-1]
  src_line=text[:boundary+match.start()].count('\n')+1
  src_loc=(str(routes_file.relative_to(a.workspace)) if routes_file.is_relative_to(a.workspace) else 'tasks/tasks_api/src/presentation/api/mod.rs')+':'+str(src_line)
  for method in re.findall(r'\b(get|post|put|patch|delete|head|options)\(',expr):
   hm=re.search(r'\b'+method+r'\((?:(\w+)::)?([a-zA-Z_]\w*)',expr)
   hkey=f"{hm.group(1)}::{hm.group(2)}" if hm and hm.group(1) else ''
   sig=handler_sigs.get(hkey,'')
   params=[]
   qm=re.search(r'Query<(\w+)>',sig)
   if qm and qm.group(1) in struct_fields:
    for qname,qtype in struct_fields[qm.group(1)]:
     params.append({'name':qname,'in':'query','required':False,'schema':field_type_schema(qtype)})
   body=None
   bm=re.search(r'Json<(\w+)>',sig)
   if method in ('post','put','patch'):
    if bm and bm.group(1) in struct_fields:
     schema_name='Tasks_'+bm.group(1)
     components[schema_name]=struct_schema(bm.group(1))
     body={'required':True,'content':{'application/json':{'schema':sref(schema_name)}}}
    elif path!='/invites/{token}/accept' and not path.endswith(('/rotate','/revoke','/discard','/complete-occurrence','/promote','/activate')):
     body={'required':'Option<Json<' not in sig,'content':{'application/json':{'schema':sref('TasksPayloadObject')}}}

   if path=='/health' and method=='get':
    responses={'200':json_resp('Tasks API service is healthy.',envelope(sref('TasksHealthData'),'health_ok'))}
    summary='Check Tasks API health'
    desc='Read-only liveness check returning a structured JSON envelope.'
   elif path=='/ready' and method=='get':
    responses={'200':json_resp('Tasks API stores are ready.',envelope(sref('TasksReadyData'),'ready')),'503':json_resp('One or more configured backing stores are unavailable.',envelope(sref('TasksReadyData'),'not_ready'))}
    summary='Check Tasks API readiness'
    desc='Read-only readiness probe verifying configured backing stores.'
   elif path=='/version' and method=='get':
    responses={'200':json_resp('Tasks API version metadata.',envelope(sref('TasksVersionData'),'version_retrieved'))}
    summary='Read running Tasks API version'
    desc='Read-only package version and ICT (+07:00) deployment timestamp without querying the database.'
   elif path=='/logs/stream' and method=='get':
    params=[{'name':'limit','in':'query','required':False,'schema':{'type':'integer','minimum':0,'maximum':256},'description':'Optional replay line count (0 to 256).'}]
    responses={'200':{'description':'Live SSE log stream.','content':{'text/event-stream':{'schema':{'type':'string'},'example':'event: log\ndata: 2026-12-26T09:00:00Z INFO tasks main Tasks API ready\n\n'}}},'403':json_resp('Administrator authorization required.',err_ref)}
    summary='Stream Tasks API logs'
    desc='Administrator-only Server-Sent Events log stream.'
   elif path=='/public/tasks/{public_share_id}' and method=='get':
    responses={'200':json_resp('Minimal public-safe task projection.',envelope(sref('TasksPublicTaskPayload'),'public_task_retrieved')),'404':json_resp('Public share not found, revoked, private, or workspace sharing disabled.',err_ref)}
    summary='Get anonymous public shared task card'
    desc='Read-only strict minimal public allowlist projection (T2.25). Private fields and identifiers are never exposed.'
   elif path.startswith('/downloads/') and path.count('/')==2 and method=='get':
    responses={'200':json_resp('Platform release metadata (primary media storage with GitHub Releases fallback).',envelope(sref('TasksPayloadObject'),'download_metadata_retrieved'))}
    summary=f'Get public {path.rsplit("/",1)[-1]} release metadata'
    desc='Public read-only release availability metadata proxied through /apps/tasks/v1.'
   elif path=='/downloads/macos/installer' and method=='get':
    responses={'200':json_resp('macOS .dmg installer availability metadata.',envelope(sref('TasksPayloadObject'),'download_metadata_retrieved'))}
    summary='Get public macOS DMG installer metadata'
    desc='Public read-only macOS disk image release availability metadata proxied through /apps/tasks/v1.'
   elif path.startswith('/downloads/') and method in ('get','head'):
    responses={'200':{'description':'Release binary artifact bytes with ETag, SHA-256, Accept-Ranges, and Content-Disposition.', 'content':{'application/octet-stream':{'schema':{'type':'string','format':'binary'}}}},'404':json_resp('Release artifact not available.',err_ref)}
    summary=f'{method.upper()} {path}'
    desc='Public proxied release artifact download backed by Tasks media storage and GitHub Releases fallback.'
   else:
    responses=standard_responses(method,path)
    summary=f'{method.upper()} {path}'
    desc='Tasks API operation proxied through /apps/tasks/v1.'
   operation('tasks',path,method,summary,desc,params,body,responses,src_loc)


def rust_parallax(repo):
 routes_file=repo/'src/presentation/api/mod.rs'
 if not routes_file.exists():return
 def sref(name):
  return {'$ref':'#/components/schemas/'+name}
 def nullable(sc):
  return {'anyOf':[sc,{'type':'null'}]}
 def envelope(data_schema, code_const=None):
  msg_props={
   'code':{'type':'string',**({'const':code_const} if code_const else {})},
   'text':{'type':'string'},
   'details':nullable({'type':'object','additionalProperties':True}),
  }
  return {
   'type':'object',
   'required':['message','data'],
   'properties':{
    'message':{'type':'object','required':['code','text'],'properties':msg_props},
    'data':data_schema,
   },
  }
 def obj_schema(props, required=None, additional=None):
  out={'type':'object','properties':props}
  if required:out['required']=required
  if additional is not None:out['additionalProperties']=additional
  return out
 s_str={'type':'string'}
 s_nstr=nullable(s_str)
 s_int={'type':'integer'}
 s_nint=nullable(s_int)
 s_bool={'type':'boolean'}
 s_nbool=nullable(s_bool)
 s_platform={'type':'string','enum':['web','linux','macos','android','quest']}
 s_cap={'type':'string','enum':['host_video','host_input','viewer','multi_monitor','android_accessibility']}
 s_local_state={'type':'string','enum':['idle','hosting','controlling','busy_local']}
 s_view_status={'type':'string','enum':['offline','idle','hosting','controlling','busy_local']}
 s_session_status={'type':'string','enum':['pending','active','closed','rejected','failed']}
 s_signal_kind={'type':'string','enum':['offer','answer','ice_candidate','consent_granted','consent_denied']}
 s_quality={'type':'string','enum':['low_latency','balanced','high_quality']}
 s_rel_platform={'type':'string','enum':['android','linux-x64','linux-amd64','macos','macos-arm64','macos-x64','quest']}
 s_artifact_kind={'type':'string','enum':['apk','tar_gz','dmg','deb']}

 components['ParallaxErrorEnvelope']=envelope({'type':'null'})
 components['ParallaxPayloadObject']={'type':'object','additionalProperties':True}
 components['ParallaxHealthData']=obj_schema({
  'status':{'type':'string','const':'ok'},
  'app_id':{'type':'string','const':'parallax'},
  'version':s_str,
 },['status','app_id','version'])
 components['ParallaxStoreCheckOutcome']=obj_schema({
  'configured':s_bool,
  'ready':s_bool,
  'status':s_str,
 },['configured','ready','status'])
 components['ParallaxReadyData']=obj_schema({
  'status':s_str,
  'app_id':{'type':'string','const':'parallax'},
  'ready':s_bool,
  'checks':{'type':'object','additionalProperties':sref('ParallaxStoreCheckOutcome'),'description':'Readiness status map by backing component.'},
 },['status','app_id','ready','checks'])
 components['ParallaxVersionData']=obj_schema({
  'app_id':{'type':'string','const':'parallax'},
  'version':s_str,
  'deployed_at':{'type':'string','format':'date-time','description':'Deployment timestamp formatted in ICT (UTC+07:00).'},
 },['app_id','version','deployed_at'])
 components['ParallaxDownloadAvailability']=obj_schema({
  'available':s_bool,
  'platform':s_rel_platform,
  'artifact_kind':s_artifact_kind,
  'version':s_nstr,
  'build_number':s_nstr,
  'filename':s_nstr,
  'size_bytes':s_nint,
  'sha256':s_nstr,
  'deployed_at':s_nstr,
  'download_path':s_str,
 },['available','platform','artifact_kind','download_path'])
 components['ParallaxAdminReleaseView']=obj_schema({
  'release_id':s_str,
  'platform':s_rel_platform,
  'artifact_kind':s_artifact_kind,
  'version':s_str,
  'build_number':s_str,
  'filename':s_str,
  'size_bytes':s_int,
  'sha256':s_str,
  'deployed_at':s_str,
  'is_active':s_bool,
  'created_at':s_str,
  'download_path':s_str,
 },['release_id','platform','artifact_kind','version','build_number','filename','size_bytes','sha256','deployed_at','is_active','created_at','download_path'],additional=True)
 components['ParallaxDeviceView']=obj_schema({
  'device_id':s_str,
  'user_uuid_id':s_str,
  'device_name':s_str,
  'platform':s_platform,
  'arch':s_str,
  'app_version':s_str,
  'engine_version':s_nstr,
  'public_key_sha256':s_str,
  'capabilities':{'type':'array','items':s_cap},
  'allow_cloud_incoming':s_bool,
  'allow_remote_input':s_bool,
  'require_consent':s_bool,
  'status':s_view_status,
  'last_seen_at':s_nstr,
  'created_at':s_str,
  'updated_at':s_str,
 },['device_id','user_uuid_id','device_name','platform','arch','app_version','public_key_sha256','capabilities','allow_cloud_incoming','allow_remote_input','require_consent','status','created_at','updated_at'])
 components['ParallaxEnrollDeviceInput']=obj_schema({
  'device_id':s_nstr,
  'device_name':s_str,
  'platform':s_platform,
  'arch':s_str,
  'app_version':s_str,
  'engine_version':s_nstr,
  'public_key':s_nstr,
  'public_key_sha256':s_nstr,
  'capabilities':{'type':'array','items':s_cap},
  'allow_cloud_incoming':s_nbool,
  'allow_remote_input':s_nbool,
  'require_consent':s_nbool,
 },['device_name','platform','arch','app_version'])
 components['ParallaxUpdateDeviceInput']=obj_schema({
  'device_name':s_nstr,
  'app_version':s_nstr,
  'engine_version':s_nstr,
  'allow_cloud_incoming':s_nbool,
  'allow_remote_input':s_nbool,
  'require_consent':s_nbool,
  'capabilities':nullable({'type':'array','items':s_cap}),
 })
 components['ParallaxHeartbeatInput']=obj_schema({
  'local_state':s_local_state,
  'app_version':s_nstr,
  'engine_version':s_nstr,
 })
 components['ParallaxHeartbeatResponse']=obj_schema({
  'device_id':s_str,
  'local_state':s_local_state,
  'ttl_seconds':s_int,
  'last_seen_at':s_str,
 },['device_id','local_state','ttl_seconds','last_seen_at'])
 components['ParallaxIceServer']=obj_schema({
  'urls':{'type':'array','items':s_str},
  'username':s_nstr,
  'credential':s_nstr,
 },['urls'])
 components['ParallaxSessionRecord']=obj_schema({
  'session_id':s_str,
  'user_uuid_id':s_str,
  'controller_device_id':s_str,
  'host_device_id':s_str,
  'transport_mode':s_str,
  'status':s_session_status,
  'end_reason':s_nstr,
  'started_at':s_str,
  'connected_at':s_nstr,
  'ended_at':s_nstr,
 },['session_id','user_uuid_id','controller_device_id','host_device_id','transport_mode','status','started_at'])
 components['ParallaxCreateSessionInput']=obj_schema({
  'controller_device_id':s_str,
  'host_device_id':s_str,
 },['controller_device_id','host_device_id'])
 components['ParallaxCreateSessionResponse']=obj_schema({
  'session':sref('ParallaxSessionRecord'),
  'ice_servers':{'type':'array','items':sref('ParallaxIceServer')},
 },['session','ice_servers'])
 components['ParallaxSignalInput']=obj_schema({
  'from_device_id':s_str,
  'signal_type':s_signal_kind,
  'payload':{'type':'object','additionalProperties':True},
 },['from_device_id','signal_type'])
 components['ParallaxCloseSessionInput']=obj_schema({
  'actor_device_id':s_nstr,
  'reason':s_nstr,
 })
 components['ParallaxUserSettings']=obj_schema({
  'user_uuid_id':s_str,
  'default_quality_preset':s_quality,
  'default_allow_clipboard':s_bool,
  'require_host_consent':s_bool,
  'updated_at':s_nstr,
 },['user_uuid_id','default_quality_preset','default_allow_clipboard','require_host_consent'])
 components['ParallaxUpdateUserSettingsInput']=obj_schema({
  'default_quality_preset':nullable(s_quality),
  'default_allow_clipboard':s_nbool,
  'require_host_consent':s_nbool,
 })

 err_ref=sref('ParallaxErrorEnvelope')
 def json_resp(desc,sc):
  return {'description':desc,'content':{'application/json':{'schema':sc}}}
 def body_ref(name, required=True):
  return {'required':required,'content':{'application/json':{'schema':sref(name)}}}

 binary_media={
  '/downloads/android/apk':'application/vnd.android.package-archive',
  '/downloads/linux-x64/tar.gz':'application/gzip',
  '/downloads/macos/installer.dmg':'application/x-apple-diskimage',
  '/downloads/macos-arm64/tar.gz':'application/gzip',
  '/downloads/macos-x64/tar.gz':'application/gzip',
  '/downloads/linux-amd64/deb':'application/vnd.debian.binary-package',
  '/downloads/quest/apk':'application/vnd.android.package-archive',
 }
 metadata_paths={
  '/downloads/android','/downloads/linux-x64','/downloads/macos',
  '/downloads/macos-arm64','/downloads/macos-x64','/downloads/linux-amd64','/downloads/quest',
 }

 text=routes_file.read_text()
 boundary=text.find('pub fn router(')
 if boundary<0:return
 router_body=text[boundary:]
 for match in re.finditer(r'\.route\(\s*"([^"]+)"\s*,',router_body):
  path=match.group(1)
  i=match.end();start=i;depth=1;quote=False
  while i<len(router_body) and depth:
   if router_body[i]=='"' and (i==0 or router_body[i-1]!='\\'):quote=not quote
   if not quote:
    if router_body[i]=='(':depth+=1
    elif router_body[i]==')':depth-=1
   i+=1
  expr=router_body[start:i-1]
  src_line=text[:boundary+match.start()].count('\n')+1
  src_loc=(str(routes_file.relative_to(a.workspace)) if routes_file.is_relative_to(a.workspace) else 'parallax/parallax_api/src/presentation/api/mod.rs')+':'+str(src_line)
  for method in re.findall(r'\b(get|post|put|patch|delete|head|options)\(',expr):
   params=[]
   body=None
   if path=='/health' and method=='get':
    responses={'200':json_resp('Parallax API service is healthy.',envelope(sref('ParallaxHealthData'),'health_ok'))}
    summary='Check Parallax API health'
    desc='Read-only liveness check returning a structured JSON envelope.'
   elif path=='/ready' and method=='get':
    responses={
     '200':json_resp('Parallax API backing components are ready.',envelope(sref('ParallaxReadyData'),'ready_ok')),
     '503':json_resp('One or more backing components are unavailable.',envelope(sref('ParallaxReadyData'),'service_not_ready')),
    }
    summary='Check Parallax API readiness'
    desc='Read-only readiness probe verifying configured backing components.'
   elif path=='/version' and method=='get':
    responses={'200':json_resp('Parallax API version metadata.',envelope(sref('ParallaxVersionData'),'version_retrieved'))}
    summary='Read running Parallax API version'
    desc='Read-only build version and ICT (UTC+07:00) deployment timestamp without querying storage.'
   elif path=='/logs/stream' and method=='get':
    params=[{'name':'limit','in':'query','required':False,'schema':{'type':'integer','minimum':0,'maximum':256},'description':'Optional replay line count (0 to 256).'}]
    responses={
     '200':{'description':'Live SSE log stream.','content':{'text/event-stream':{'schema':{'type':'string'},'example':'event: log\ndata: 2026-12-30T12:00:00Z INFO parallax main Parallax API ready\n\n'}}},
     '403':json_resp('Administrator authorization required.',err_ref),
     '422':json_resp('Invalid limit parameter; expected integer between 0 and 256.',err_ref),
     '503':json_resp('Log source unavailable.',err_ref),
    }
    summary='Stream Parallax API logs'
    desc='Administrator-only Server-Sent Events live log stream.'
   elif path in metadata_paths and method in ('get','head','options'):
    plat=path.rsplit('/',1)[-1]
    if method=='options':
     responses={'204':{'description':'Allowed download metadata methods and CORS preflight headers.'}}
     summary=f'Inspect {plat} release metadata options'
     desc='Public preflight and method discovery for release availability metadata.'
    elif method=='head':
     responses={'200':{'description':'Release metadata headers without a response body.'}}
     summary=f'Check {plat} release metadata headers'
     desc='Public read-only metadata header probe without a response body.'
    else:
     responses={'200':json_resp('Release availability metadata.',envelope(sref('ParallaxDownloadAvailability'),'download_metadata_retrieved'))}
     summary=f'Get public {plat} release metadata'
     desc='Public read-only release availability metadata proxied through /apps/parallax/v1.'
   elif path in binary_media and method in ('get','head','options'):
    media=binary_media[path]
    if method=='options':
     responses={'204':{'description':'Allowed download artifact methods and range headers.'}}
     summary=f'Inspect options for {path}'
     desc='Public preflight and method discovery for release binary download.'
    else:
     params=[
      {'name':'Range','in':'header','required':False,'schema':s_str,'description':'Optional single byte range (bytes=start-end). Satisfiable ranges return 206; unsatisfiable ranges return 416.'},
      {'name':'If-Range','in':'header','required':False,'schema':s_str,'description':'Optional quoted ETag guard for partial range requests.'},
     ]
     common_headers={
      'Content-Type':{'description':'Artifact media type.','schema':{'type':'string','example':media}},
      'Content-Length':{'description':'Response representation length in bytes.','schema':{'type':'integer','format':'int64'}},
      'ETag':{'description':'Quoted SHA-256 entity tag.','schema':s_str},
      'X-Content-SHA256':{'description':'Hex-encoded SHA-256 digest of the complete release file.','schema':s_str},
      'Accept-Ranges':{'description':'Byte range support indicator.','schema':{'type':'string','example':'bytes'}},
      'Content-Disposition':{'description':'Attachment download filename.','schema':s_str},
     }
     partial_headers={**common_headers,'Content-Range':{'description':'Returned byte interval and total artifact length.','schema':{'type':'string','example':'bytes 0-1023/65536'}}}
     responses={
      '200':{'description':'Complete verified release artifact.' if method=='get' else 'Complete artifact headers without a response body.','headers':common_headers},
      '206':{'description':'Partial verified release artifact byte range.' if method=='get' else 'Partial range headers without a response body.','headers':partial_headers},
      '404':json_resp('No active release artifact is available for this platform.',err_ref),
      '416':{'description':'Requested byte range is not satisfiable.','headers':{'Content-Range':{'description':'Complete artifact size for unsatisfiable range.','schema':{'type':'string','example':'bytes */65536'}}}},
      '503':json_resp('Release artifact storage is temporarily unavailable.',err_ref),
     }
     if method=='get':
      responses['200']['content']={media:{'schema':{'type':'string','format':'binary'}}}
      responses['206']['content']={media:{'schema':{'type':'string','format':'binary'}}}
     summary=f'{method.upper()} {path}'
     desc='Public proxied Parallax release binary download with byte-range, If-Range, and SHA-256 verification headers.'
   elif path=='/admin/releases' and method=='get':
    params=[{'name':'platform','in':'query','required':False,'schema':s_rel_platform,'description':'Optional release platform filter.'}]
    responses={
     '200':json_resp('Registered Parallax releases.',envelope(obj_schema({'releases':{'type':'array','items':sref('ParallaxAdminReleaseView')}},['releases']),'releases_listed')),
     '400':json_resp('Unsupported platform query value.',err_ref),
     '403':json_resp('Administrator authorization required.',err_ref),
    }
    summary='List Parallax releases'
    desc='Administrator-only listing of staged and active Parallax release artifacts.'
   elif path=='/admin/releases' and method=='post':
    body={
     'required':True,
     'content':{
      'multipart/form-data':{
       'schema':{
        'type':'object',
        'required':['file','platform','version'],
        'properties':{
         'file':{'type':'string','format':'binary','description':'Verified release artifact binary.'},
         'platform':s_rel_platform,
         'version':{'type':'string','description':'Semantic version string.'},
         'artifact_kind':s_artifact_kind,
         'build_number':{'type':'string','description':'Optional build number string (defaults to 1).'},
         'filename':{'type':'string','description':'Optional public download filename.'},
         'deployed_at':{'type':'string','format':'date-time','description':'Optional ICT deployment timestamp.'},
         'activate':{'type':'boolean','default':True,'description':'Whether to activate the uploaded release immediately.'},
        },
       }
      }
     }
    }
    responses={
     '201':json_resp('Release uploaded and stored.',envelope(obj_schema({'release':sref('ParallaxAdminReleaseView')},['release']),'release_uploaded')),
     '400':json_resp('Invalid multipart upload or field value.',err_ref),
     '403':json_resp('Administrator authorization required.',err_ref),
    }
    summary='Upload Parallax release artifact'
    desc='Administrator-only multipart release publication into private release storage.'
   elif path=='/admin/releases/{release_id}/activate' and method=='post':
    responses={
     '200':json_resp('Release activated as current download for its platform.',envelope(obj_schema({'release':sref('ParallaxAdminReleaseView')},['release']),'release_activated')),
     '403':json_resp('Administrator authorization required.',err_ref),
     '404':json_resp('Release was not found.',err_ref),
    }
    summary='Activate Parallax release'
    desc='Administrator-only promotion of a stored release to active status for its platform.'
   elif path=='/admin/releases/{release_id}' and method=='delete':
    responses={
     '204':{'description':'Release deleted.'},
     '403':json_resp('Administrator authorization required.',err_ref),
     '404':json_resp('Release was not found.',err_ref),
    }
    summary='Delete Parallax release'
    desc='Administrator-only removal of a stored release record and artifact.'
   elif path=='/devices' and method=='get':
    responses={
     '200':json_resp('Enrolled account devices with live presence status.',envelope(obj_schema({'devices':{'type':'array','items':sref('ParallaxDeviceView')}},['devices']),'devices_listed')),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session authorization required.',err_ref),
    }
    summary='List enrolled Parallax devices'
    desc='List enrolled devices owned by the authenticated account with live availability status.'
   elif path=='/devices' and method=='post':
    body=body_ref('ParallaxEnrollDeviceInput')
    responses={
     '201':json_resp('Device enrolled.',envelope(obj_schema({'device':sref('ParallaxDeviceView')},['device']),'device_enrolled')),
     '400':json_resp('Invalid device enrollment payload.',err_ref),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session or CSRF authorization failed.',err_ref),
     '409':json_resp('Device identity already enrolled.',err_ref),
    }
    summary='Enroll Parallax device'
    desc='Enroll a new desktop, mobile, headset, or web device under the authenticated account.'
   elif path=='/devices/{device_id}' and method=='patch':
    body=body_ref('ParallaxUpdateDeviceInput')
    responses={
     '200':json_resp('Device updated.',envelope(obj_schema({'device':sref('ParallaxDeviceView')},['device']),'device_updated')),
     '400':json_resp('Invalid device update payload.',err_ref),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session or CSRF authorization failed.',err_ref),
     '404':json_resp('Device was not found.',err_ref),
    }
    summary='Update Parallax device'
    desc='Rename an owned device or update its remote access permissions and capabilities.'
   elif path=='/devices/{device_id}' and method=='delete':
    responses={
     '200':json_resp('Device revoked and any open sessions closed.',envelope(obj_schema({'device_id':s_str,'closed_sessions':{'type':'array','items':s_str}},['device_id','closed_sessions']),'device_revoked')),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session or CSRF authorization failed.',err_ref),
     '404':json_resp('Device was not found.',err_ref),
    }
    summary='Revoke Parallax device'
    desc='Revoke an owned device and close any active cloud sessions using that device.'
   elif path=='/devices/{device_id}/heartbeat' and method=='post':
    body=body_ref('ParallaxHeartbeatInput',required=False)
    responses={
     '200':json_resp('Presence heartbeat recorded.',envelope(sref('ParallaxHeartbeatResponse'),'heartbeat_recorded')),
     '400':json_resp('Invalid heartbeat payload.',err_ref),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session or CSRF authorization failed.',err_ref),
     '404':json_resp('Device was not found.',err_ref),
    }
    summary='Send Parallax device heartbeat'
    desc='Update ephemeral online presence and local session lock state for an owned device.'
   elif path=='/devices/{device_id}/events' and method=='get':
    responses={
     '200':{'description':'Real-time Server-Sent Events signaling stream for an owned device.','headers':{'Cache-Control':{'description':'No-store streaming directive.','schema':{'type':'string','example':'no-store'}},'X-Accel-Buffering':{'description':'Disable proxy buffering for real-time delivery.','schema':{'type':'string','example':'no'}}},'content':{'text/event-stream':{'schema':{'type':'string'},'example':'event: session_requested\ndata: {"session_id":"00000000-0000-4000-8000-000000000001"}\n\n'}}},
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session authorization required.',err_ref),
     '404':json_resp('Device was not found.',err_ref),
    }
    summary='Stream Parallax device events'
    desc='Long-lived Server-Sent Events stream delivering incoming session requests, WebRTC signals, and remote disconnect events for an owned device.'
   elif path=='/sessions' and method=='get':
    params=[{'name':'limit','in':'query','required':False,'schema':{'type':'integer','minimum':1,'maximum':200,'default':50},'description':'Maximum number of recent sessions to return.'}]
    responses={
     '200':json_resp('Account session history retrieved.',envelope(obj_schema({'sessions':{'type':'array','items':sref('ParallaxSessionRecord')}},['sessions']),'sessions_listed')),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session authorization required.',err_ref),
    }
    summary='List Parallax cloud sessions'
    desc='List active and recent cloud remote-control sessions for the authenticated account.'
   elif path=='/sessions' and method=='post':
    body=body_ref('ParallaxCreateSessionInput')
    responses={
     '201':json_resp('Cloud session created with ICE servers.',envelope(sref('ParallaxCreateSessionResponse'),'session_created')),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session or CSRF authorization failed.',err_ref),
     '404':json_resp('Controller or host device was not found.',err_ref),
     '409':json_resp('Anti-loop or busy lock conflict prevented starting the session.',err_ref),
     '422':json_resp('Invalid session request or self-connection attempt.',err_ref),
    }
    summary='Create Parallax cloud session'
    desc='Start a direct peer-to-peer WebRTC remote session between two owned devices, enforcing single-hop anti-loop locks.'
   elif path=='/sessions/{session_id}/signals' and method=='post':
    body=body_ref('ParallaxSignalInput')
    responses={
     '202':json_resp('WebRTC signaling payload relayed to peer.',envelope(obj_schema({'session_id':s_str,'signal_type':s_signal_kind,'to_device_id':s_str,'relayed':s_bool},['session_id','signal_type','to_device_id','relayed']),'signal_relayed')),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session or CSRF authorization failed.',err_ref),
     '404':json_resp('Session was not found.',err_ref),
     '409':json_resp('Session is no longer open for signaling.',err_ref),
    }
    summary='Relay Parallax WebRTC signal'
    desc='Relay an SDP offer, SDP answer, ICE candidate, or consent decision between the two devices in an open session.'
   elif path=='/sessions/{session_id}/close' and method=='post':
    body=body_ref('ParallaxCloseSessionInput',required=False)
    responses={
     '200':json_resp('Session closed and both devices released to idle.',envelope(obj_schema({'session':sref('ParallaxSessionRecord')},['session']),'session_closed')),
     '400':json_resp('Invalid close payload.',err_ref),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session or CSRF authorization failed.',err_ref),
     '404':json_resp('Session was not found.',err_ref),
    }
    summary='Close Parallax cloud session'
    desc='Close an open cloud session and release both participating devices.'
   elif path=='/me/settings' and method=='get':
    responses={
     '200':json_resp('Account Parallax preferences retrieved.',envelope(obj_schema({'settings':sref('ParallaxUserSettings')},['settings']),'user_settings_retrieved')),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session authorization required.',err_ref),
    }
    summary='Read Parallax account settings'
    desc='Read authenticated user preferences for quality preset, clipboard sharing, and host consent.'
   elif path=='/me/settings' and method=='patch':
    body=body_ref('ParallaxUpdateUserSettingsInput')
    responses={
     '200':json_resp('Account Parallax preferences updated.',envelope(obj_schema({'settings':sref('ParallaxUserSettings')},['settings']),'user_settings_updated')),
     '400':json_resp('Invalid settings payload.',err_ref),
     '401':json_resp('Authentication required.',err_ref),
     '403':json_resp('Session or CSRF authorization failed.',err_ref),
    }
    summary='Update Parallax account settings'
    desc='Update authenticated user preferences for quality preset, clipboard sharing, and host consent.'
   else:
    responses={'200':json_resp('Successful Parallax response.',envelope(sref('ParallaxPayloadObject')))}
    summary=f'{method.upper()} {path}'
    desc='Parallax API operation proxied through /apps/parallax/v1.'
   operation('parallax',path,method,summary,desc,params,body,responses,src_loc)


registry=json.loads((ROOT/'src/core/apps.json').read_text())
for app,folder in [('gateway','api_for_apps')]+[(app,v['source']) for app,v in registry.items() if v['language']=='python']:
 repo=a.workspace/folder
 if app=='gateway' and (ROOT/'src/presentation/assets/gateway_contracts.json').exists():
  central=json.loads((ROOT/'src/presentation/assets/gateway_contracts.json').read_text());components.update(central['schemas']);operations.update(central['paths']);seen.update((path,method) for path,methods in central['paths'].items() for method in methods)
 elif repo.exists():python_app(app,repo)
 else:gaps.append({'app':app,'gaps':['Source repository not available']})
rust_reports(a.workspace/'reports')
rust_annotations(resolve_app_repo(a.workspace,'annotations','annotations_api'))
rust_autodroid(a.workspace/'autodroid')
rust_certifications(a.workspace/'certifications_api')
rust_tasks(resolve_app_repo(a.workspace,'tasks','tasks_api'))
rust_parallax(resolve_app_repo(a.workspace,'parallax','parallax_api'))
cortex_new,cortex_old=rust_cortex(a.workspace/'cortex_api')

def apple_download_contract(app, repo):
 source=repo/('src/presentation/apple_downloads.rs' if app=='cortex' else 'lib/presentation/app_downloads.rs')
 if not source.exists() or 'AppleRelease' not in source.read_text():return
 location=str(source.relative_to(a.workspace))
 for platform in ('macos-arm64','macos-x64','ios'):
  path='/downloads/'+platform
  ready={'type':'object','properties':{'available':{'const':True},'platform':{'const':platform},'version':{'type':'string'},'build_number':{'type':'integer','minimum':1}},'required':['available','platform','version','build_number']}
  if platform=='ios':
   ready['properties'].update({'distribution':{'enum':['app_store','testflight']},'install_url':{'type':'string','format':'uri'}})
   ready['required']+=['distribution','install_url']
  else:
   ready['properties'].update({'distribution':{'const':'developer_id_notarized'},'download_path':{'const':'/apps/'+app+'/v1'+path+'/zip'},'filename':{'type':'string'},'size_bytes':{'type':'integer','minimum':1},'sha256':{'type':'string','pattern':'^[A-Fa-f0-9]{64}$'},'architectures':{'type':'array','items':{'enum':['arm64','x86_64']}},'minimum_os_version':{'type':'string'}})
   ready['required']+=['distribution','download_path','filename','size_bytes','sha256','architectures','minimum_os_version']
  schema={'oneOf':[{'type':'object','properties':{'available':{'const':False},'platform':{'const':platform}},'required':['available','platform']},ready]}
  if app=='cortex':schema={'type':'object','properties':{'message':{'type':'string'},'data':schema},'required':['message','data']}
  operation(app,path,'get','Read '+platform+' installation channel','Read-only operator-approved Apple channel. Missing configuration is available=false; invalid configuration is503. macOS requires signing/notarization readiness evidence; iOS exposes only an approved App Store or TestFlight URL. No unsigned application or simulator installer. This source contract does not claim deployment availability.',[],None,{'200':{'description':'Verified channel metadata or explicit unavailable state.','content':{'application/json':{'schema':schema}}},'503':{'description':'Configured release cannot be verified.'}},location)
  if platform!='ios':
   for method in ('get','head'):
    responses={'200':{'description':'Verified Mac ZIP bytes.' if method=='get' else 'Mac ZIP headers without a response body.','headers':{'Content-Length':{'schema':{'type':'integer'}},'ETag':{'schema':{'type':'string'},'description':'Quoted SHA-256 digest.'},'Content-Disposition':{'schema':{'type':'string'}}}},'404':{'description':'No configured release exists.'},'503':{'description':'Release source or scoped release bytes are unavailable or invalid.'}}
    if method=='get':responses['200']['content']={'application/zip':{'schema':{'type':'string','format':'binary'}}}
    # Replace only these newly reviewed concrete operations, not sibling contracts.
    full='/apps/'+app+'/v1'+path+'/zip';seen.discard((full,method));operations.get(full,{}).pop(method,None)
    operation(app,path+'/zip',method,'Download verified Mac ZIP','Fixed gateway byte route. Uses app-scoped release storage. No caller URL or raw storage reference is accepted. GET checks size, digest and terminal EOF before releasing the final chunk.',[],None,responses,location)
apple_download_contract('certifications',a.workspace/'certifications_api')
apple_download_contract('cortex',a.workspace/'cortex_api')
version_source=a.workspace/'cortex_api/src/presentation/version.rs'
if version_source.exists():
 operation('cortex','/version','get','Read running Cortex version','Read-only running package version and deployment timestamp, normalized to ICT. Missing deployment time remains null. No model, database or configuration secrets are returned.',[],None,{'200':{'description':'Running version metadata.','content':{'application/json':{'schema':{'type':'object','properties':{'message':{'type':'object','properties':{'code':{'const':'version_retrieved'},'text':{'type':'string'}}},'data':{'type':'object','properties':{'app_id':{'const':'cortex'},'version':{'type':'string'},'deployed_at':{'type':['string','null'],'format':'date-time'}},'required':['app_id','version','deployed_at']}},'required':['message','data']}}}}},str(version_source.relative_to(a.workspace)))
# The remote event request/stream intentionally carries an open-ended payload
# for several event kinds. Attach the two versioned progress payloads whose
# exact wire shapes are now part of the public API contract.
cli_prefix='Cortex_src_domain_services_remote_cli_'
cli_catalog_key=cli_prefix+'CliCommandCatalog'
cli_descriptor_key=cli_prefix+'CliCommandDescriptor'
cli_result_key=cli_prefix+'CliCommandResult'
cli_catalog_ref={'$ref':'#/components/schemas/'+cli_catalog_key}
cli_result_ref={'$ref':'#/components/schemas/'+cli_result_key}
if cli_catalog_key in components:
 components[cli_catalog_key]['properties']['version']={'type':'integer','const':1}
 components[cli_catalog_key]['x-maxSerializedBytes']=8192
 commands=components[cli_catalog_key]['properties'].get('commands',{})
 commands['maxItems']=16
if cli_descriptor_key in components:
 descriptor=components[cli_descriptor_key]['properties']
 descriptor['name']={'type':'string','pattern':'^/[a-z][a-z0-9_-]{0,31}$','maxLength':33}
 descriptor['description']={'type':'string','minLength':1,'maxLength':256,'x-maxUtf8Bytes':256,'x-trimmed':True,'description':'Trimmed nonempty text; control characters are rejected.'}
if cli_result_key in components:
 components[cli_result_key]['properties']['version']={'type':'integer','const':1}
 components[cli_result_key]['properties']['text']={'type':'string','minLength':1,'maxLength':16384,'x-maxUtf8Bytes':16384,'description':'Multiline output permits line-feed and tab; other control characters are rejected.'}
optional_turn_id={'anyOf':[{'type':'string'},{'type':'null'}],'description':'Optional turn identifier associated with this event.'}
cli_event_schema={'type':'object','required':['stage','message','command_catalog'],'additionalProperties':False,'properties':{
 'stage':{'type':'string','const':'cli_commands_v1'},
 'message':{'type':'string','const':'CLI commands available'},
 'turn_id':optional_turn_id,
 'command_catalog':cli_catalog_ref}}
cli_result_event_schema={'type':'object','required':['stage','message','command_id','status'],'additionalProperties':False,'properties':{
 'stage':{'type':'string','const':'cli_command_result_v1'},
 'message':{'type':'string','maxLength':256,'x-maxUtf8Bytes':256,'x-singleLine':True,'description':'Short single-line status label.'},
 'turn_id':optional_turn_id,
 'command_id':{'type':'integer','minimum':1,'maximum':9223372036854775807},
 'status':{'type':'string','enum':['completed','failed','unsupported']},
 'command_result':cli_result_ref}}
reserved_cli_payload={'anyOf':[
 {'type':'object','required':['stage'],'properties':{'stage':{'const':'cli_commands_v1'}}},
 {'type':'object','required':['stage'],'properties':{'stage':{'const':'cli_command_result_v1'}}},
 {'type':'object','required':['command_catalog']},
 {'type':'object','required':['command_result']}]}
other_progress_payload={'description':'Any JSON payload for ordinary progress events, excluding fields and stage names reserved for the typed CLI payloads.','not':reserved_cli_payload}
cli_progress_payload={'oneOf':[cli_event_schema,cli_result_event_schema,other_progress_payload]}
post_cli_req='Cortex_src_presentation_remote_cli_PostCliEventReq'
remote_cli_event='Cortex_src_domain_services_remote_cli_RemoteCliEvent'
for event_schema in (post_cli_req,remote_cli_event):
 if event_schema not in components or 'payload' not in components[event_schema].get('properties',{}):continue
 # Keep ordinary RemoteEventKind payloads wire-compatible with serde_json::Value.
 # Only Progress opts into the two strict typed contracts; reserved stage/data
 # markers are rejected for every other event kind by the producer validator.
 components[event_schema].setdefault('allOf',[]).append({
  'if':{'required':['kind'],'properties':{'kind':{'const':'progress'}}},
  'then':{'properties':{'payload':cli_progress_payload}},
  'else':{'properties':{'payload':{'not':reserved_cli_payload}}}})
for method in ('post','get'):
 path='/apps/cortex/v1/remote/sessions/{id}/events'
 if path in operations and method in operations[path]:
  operations[path][method]['x-remote-cli-progress-payloads']=[cli_event_schema,cli_result_event_schema]
  if method=='get':
   operations[path][method]['x-event-data-schema']={'$ref':'#/components/schemas/'+remote_cli_event}
  if method=='post':operations[path][method]['x-discovery-gaps']=[]
operation('gateway','/apps/api/v1/logs/stream','get','Stream gateway logs','Server-sent events from the running gateway. Only administrators can connect. Events are transient and bounded; slow consumers receive gap events. Authorization is rechecked during the connection.',[],None,{'200':{'description':'Live SSE log stream.','content':{'text/event-stream':{'schema':{'type':'string'},'example':'event: log\ndata: gateway ready\n\n'}}},'403':{'description':'Administrator authorization required.'}},'src/presentation/logs.rs')
if OVERRIDE.exists():
 for key,override in json.loads(OVERRIDE.read_text()).items():
  method,path=key.split(' ',1)
  if path in operations and method.lower() in operations[path]:
   op=operations[path][method.lower()]
   # This accepted override owns the Memory operation prose and success/other
   # responses, but its generic 400 must not erase the source-derived misuse contract.
   memory_items_400=op.get('responses',{}).get('400') if method.lower()=='get' and path=='/apps/cortex/v1/memory-graph/items' else None
   op.update(override)
   if memory_items_400 is not None:op.setdefault('responses',{})['400']=memory_items_400
# Missing sources retain centrally owned last-known contracts instead of deleting documentation.
CENTRAL_OUT=pathlib.Path(__file__).resolve().parents[1]/'src/presentation/assets/openapi.json'
previous=json.loads(OUT.read_text()) if OUT.exists() else json.loads(CENTRAL_OUT.read_text()) if CENTRAL_OUT.exists() else {}
for app,entry in registry.items():
 repo=resolve_app_repo(a.workspace,app,entry['source'])
 if not repo.exists() or entry['language']=='rust' and not (repo/('src/presentation' if app in ('cortex','tasks','parallax') else 'lib/presentation/mod.rs' if app in ('annotations','autodroid','certifications') else 'engine/src/presentation/api/server.rs')).exists():
  for path,ms in previous.get('paths',{}).items():
   for method,op in ms.items():
    if op.get('tags')==[app]:operations.setdefault(path,{})[method]=op
  for name,model in previous.get('components',{}).get('schemas',{}).items():components.setdefault(name,model)
  if entry['language']=='rust':gaps.append({'app':app,'gaps':['Source unavailable; retaining last central contract']})
  continue
 digest=source_hash(repo,'rs' if entry['language']=='rust' else 'py')
 for path,ms in operations.items():
  for method,op in ms.items():
   if op.get('tags')==[app] and 'x-source-tree-sha256' not in op:op['x-source-tree-sha256']=digest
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

# Remove only obsolete Cortex models after all live operation references settle.
for name,model in previous.get('components',{}).get('schemas',{}).items():components.setdefault(name,model)
def component_refs(value):
 if isinstance(value,dict):
  ref=value.get('$ref','')
  if ref.startswith('#/components/schemas/'):yield ref.rsplit('/',1)[-1]
  for child in value.values():yield from component_refs(child)
 elif isinstance(value,list):
  for child in value:yield from component_refs(child)
used=set(component_refs(operations)) | set(components.keys());pending=list(used)
while pending:
 ref=pending.pop()
 if ref not in components:
  if ref in previous.get('components',{}).get('schemas',{}):
   components[ref]=previous['components']['schemas'][ref]
  elif ref in ACCEPTED_PRIOR_SCHEMAS:
   components[ref]=ACCEPTED_PRIOR_SCHEMAS[ref]
 if ref in components:
  for r in component_refs(components[ref]):
   if r not in used:
    used.add(r);pending.append(r)
for name in cortex_new|cortex_old:
 if name not in used:components.pop(name,None)
gaps=[g for g in gaps if g.get('path') not in operations or operations[g['path']].get(g.get('method',''),{}).get('x-discovery-gaps')]
result={'openapi':'3.1.0','info':{'title':'Asodya Application Gateway API','version':__import__('tomllib').loads((ROOT/'Cargo.toml').read_text())['package']['version'],'description':'Central English documentation for authentication, support, telemetry and every registered application. Documentation is public. Operation permissions remain enforced. All contracts and explanatory content are owned by api_for_apps. Source discovery never fetches downstream OpenAPI documents. Backends receive x-display-name only when account identity is attached and a first or last name exists. The value joins nonblank stored first and last names with one space and percent-encodes their UTF-8 bytes. Decode once with a UTF-8 percent decoder, not a form decoder. Client-sent copies are removed on all proxy routes. No route or setting is added.'},'servers':[{'url':'https://api.asodya.com'}],'paths':dict(sorted(operations.items())),'components':{'schemas':components,'securitySchemes':{'SessionCookie':{'type':'apiKey','in':'cookie','name':'sid'},'AdminKey':{'type':'apiKey','in':'header','name':'Authorization'},'EngineBearer':{'type':'http','scheme':'bearer','bearerFormat':'opaque'}}},'x-discovery-gaps':gaps}
if a.path_prefix:
 import copy
 selected=lambda path:any(path.startswith(prefix) for prefix in a.path_prefix)
 scoped=copy.deepcopy(previous)
 scoped.setdefault('info',{})['version']=result['info']['version']
 scoped.setdefault('paths',{})
 scoped['paths']={path:ops for path,ops in scoped['paths'].items() if not selected(path)}
 scoped['paths'].update({path:dict(sorted(ops.items())) for path,ops in result['paths'].items() if selected(path)})
 required=set(component_refs({path:ops for path,ops in result['paths'].items() if selected(path)}))
 pending=list(required)
 while pending:
  name=pending.pop()
  if name in result['components']['schemas']:
   for ref in component_refs(result['components']['schemas'][name]):
    if ref not in required:required.add(ref);pending.append(ref)
 for name in sorted(required):
  if name in result['components']['schemas']:
   scoped.setdefault('components',{}).setdefault('schemas',{})[name]=result['components']['schemas'][name]
 if any(p.startswith('/apps/autodroid/v1') for p in a.path_prefix):
  schemas_map=scoped.setdefault('components',{}).setdefault('schemas',{})
  for name in list(schemas_map):
   if name.startswith('Autodroid') and name not in required:
    schemas_map.pop(name,None)
 if any(p.startswith('/apps/parallax/v1') for p in a.path_prefix):
  schemas_map=scoped.setdefault('components',{}).setdefault('schemas',{})
  for name in list(schemas_map):
   if name.startswith('Parallax') and name not in required:
    schemas_map.pop(name,None)
 scoped.setdefault('components',{})['securitySchemes']=result['components']['securitySchemes']
 scoped['x-discovery-gaps']=[gap for gap in previous.get('x-discovery-gaps',[]) if not selected(gap.get('path',''))]+[gap for gap in result.get('x-discovery-gaps',[]) if selected(gap.get('path',''))]
 result=scoped
dangling=check_local_refs(result)
if dangling:
 raise SystemExit('Dangling schema references found ('+str(len(dangling))+'): '+', '.join(dangling))
rendered=json.dumps(result,indent=2,sort_keys=True)+'\n'
if a.check:
 if not OUT.exists() or OUT.read_text()!=rendered:raise SystemExit('Central contracts differ from source; regenerate and review')
else:OUT.write_text(rendered)
print(sum(len(x) for x in operations.values()),'operations;',len(gaps),'explicit discovery gaps')
