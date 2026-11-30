import copy
import importlib.machinery
import importlib.util
import unittest
from pathlib import Path
HERE=Path(__file__).resolve().parent
loader=importlib.machinery.SourceFileLoader('completion_check',str(HERE/'check'))
spec=importlib.util.spec_from_loader(loader.name,loader);module=importlib.util.module_from_spec(spec);loader.exec_module(module)
class CoherenceTests(unittest.TestCase):
 def setUp(self):
  identity={'git_head':'abc','git_status':[],'files_sha256':{'ruscodium/src/lib.rs':'123'}}
  self.a={'source_identity_before':identity,'source_identity_after':copy.deepcopy(identity),'source_identity_unchanged':True,'native_revision':'abc','binaries_sha256':{'/smoke/ruscodium':'a','/smoke/cpp_inventory':'b'}}
  self.b=copy.deepcopy(self.a);self.b['binaries_sha256']={'/functional/ruscodium':'a','/functional/cpp_inventory':'b'}
 def test_matching_frozen_runs(self):module.verify_coherence(self.a,self.b,'abc')
 def test_agreeing_but_stale_binaries_rejected(self):
  build={'binaries_sha256':{'/build/ruscodium':'fresh','/build/cpp_inventory':'b'}}
  module.verify_coherence(self.a,self.b,'abc')
  with self.assertRaisesRegex(ValueError,'fresh release build'):
   module.verify_built_binaries(build,self.a,self.b)
 def test_different_binary_rejected(self):
  self.b['binaries_sha256']['/functional/ruscodium']='other'
  with self.assertRaises(ValueError):module.verify_coherence(self.a,self.b,'abc')
 def test_dirty_relevant_source_rejected(self):
  for report in (self.a,self.b):
   report['source_identity_before']['git_status']=[' M ruscodium/src/lib.rs'];report['source_identity_after']['git_status']=[' M ruscodium/src/lib.rs']
  with self.assertRaises(ValueError):module.verify_coherence(self.a,self.b,'abc')
 def test_different_commit_rejected(self):
  with self.assertRaises(ValueError):module.verify_coherence(self.a,self.b,'other')
 def test_drift_between_suites_rejected(self):
  self.b['source_identity_before']['files_sha256']['ruscodium/src/lib.rs']='different';self.b['source_identity_after']['files_sha256']['ruscodium/src/lib.rs']='different'
  with self.assertRaises(ValueError):module.verify_coherence(self.a,self.b,'abc')
class AggregateTests(unittest.TestCase):
 def setUp(self):
  files={'ruscodium/src/template/graph.rs':'g','ruscodium/src/template/native_comments.rs':'c',
   'ruscodium/tools/cpp-completion/commonmark/spec-0.31.2.txt':'s',
   'ruscodium/tools/cpp-completion/commonmark/mixed/000.md':'m',
   'gluecodium/build/install/gluecodium/lib/app.jar':'j','ruscodium/tools/enum-errors-oracle/check':'e',
   'gluecodium/src/main/resources/templates/cpp/x.mustache':'t'}
  files.update({f'ruscodium/tools/cpp-completion/commonmark/mixed/{i:03}.md':str(i) for i in range(25)})
  files.update({f'gluecodium/src/main/resources/templates/cpp/{i}.mustache':str(i) for i in range(314)})
  self.before={'git_head':'abc','git_status':[],'files_sha256':files};self.after=copy.deepcopy(self.before)
  self.smoke={'source_identity_before':copy.deepcopy(self.before),'source_identity_after':copy.deepcopy(self.before),'source_identity_unchanged':True,'native_revision':'abc','binaries_sha256':{'/smoke/ruscodium':'x'}}
  self.functional=copy.deepcopy(self.smoke);self.functional['binaries_sha256']={'/functional/ruscodium':'x'}
  self.markdown={'cases':652,'matches':652,'mismatches':[],'mixed_cases':25,'mixed_matches':25,'mixed_mismatches':[],'native_source_sha256':{'graph.rs':'g','native_comments.rs':'c'},'spec_sha256':'s','mixed_inputs_sha256':{f'{i:03}.md':str(i) for i in range(25)},'jvm_jars_sha256':{'app.jar':'j'}}
  counts={'baseline':26,'names-values':26,'package':26,'throw-target':26,'owners':30,'no-output':18,'default':22,'custom':22}
  cases={name:{'files':{str(i):{} for i in range(count)},'consumer_compiled_and_ran':name in ('baseline','owners','default','custom')} for name,count in counts.items()}
  self.m15={'cases':cases,'git_head':'abc','source_sha256':{'ruscodium/tools/enum-errors-oracle/check':'e'},'template_sha256':dict({'cpp/x.mustache':'t'},**{f'cpp/{i}.mustache':str(i) for i in range(314)}),'jvm_libraries_sha256':{'app.jar':'j'}}
 def verify(self):module.verify_aggregate(self.before,self.after,self.smoke,self.functional,self.markdown,self.m15,'abc')
 def test_frozen_aggregate_passes(self):self.verify()
 def test_post_functional_input_change_fails(self):
  self.after['files_sha256']['ruscodium/tools/cpp-completion/commonmark/mixed/000.md']='modified'
  with self.assertRaises(ValueError):self.verify()
 def test_changed_markdown_copied_source_fails(self):
  self.markdown['native_source_sha256']['native_comments.rs']='different'
  with self.assertRaises(ValueError):self.verify()
 def test_partial_markdown_corpus_fails(self):
  self.markdown['mixed_matches']=24
  with self.assertRaises(ValueError):self.verify()
 def test_missing_m15_case_fails(self):
  self.m15['cases'].pop('owners')
  with self.assertRaises(ValueError):self.verify()
 def test_changed_m15_helper_fails(self):
  self.m15['source_sha256']['ruscodium/tools/enum-errors-oracle/check']='different'
  with self.assertRaises(ValueError):self.verify()

if __name__=='__main__':unittest.main()
