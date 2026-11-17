
void FUN_6f0ac180(undefined4 param_1,undefined4 param_2,undefined4 param_3)

{
  int iVar1;
  undefined4 *in_ECX;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8b5318;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f0bddc0(param_1,param_2,param_3);
  local_8 = 0;
  *in_ECX = CCheckBox::vftable;
  in_ECX[0x2d] = CCheckBox::vftable;
  in_ECX[0x79] = 0;
  in_ECX[0x7a] = 0;
  FUN_6f0bf320(1);
  FUN_6f0be300(0x80);
  iVar1 = FUN_6f0be360(0x20);
  if (iVar1 != 0) {
    FUN_6f0bf2f0(0x20);
    FUN_6f0ac320();
  }
  FUN_6f056af0(0x40060064,0x40060064,in_ECX);
  ExceptionList = local_10;
  return;
}

