
void FUN_6f039300(undefined4 param_1,undefined4 param_2)

{
  uint uVar1;
  undefined4 in_ECX;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8b0098;
  local_10 = ExceptionList;
  uVar1 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  FUN_6f055ce0(in_ECX);
  local_8 = 0;
  FUN_6f056c60(param_2);
  FUN_6f0391f0(uVar1);
  local_8 = 0xffffffff;
  FUN_6f055e50();
  ExceptionList = local_10;
  return;
}

