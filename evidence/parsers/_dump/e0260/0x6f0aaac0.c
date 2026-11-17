
void FUN_6f0aaac0(undefined4 param_1,undefined4 param_2,undefined4 param_3)

{
  undefined4 *in_ECX;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8b51a8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f0bddc0(param_1,param_2,param_3);
  local_8 = 0;
  *in_ECX = CButtonFrame::vftable;
  in_ECX[0x2d] = CButtonFrame::vftable;
  FUN_6f056af0(0x40060064,0x40060064,in_ECX);
  ExceptionList = local_10;
  return;
}

