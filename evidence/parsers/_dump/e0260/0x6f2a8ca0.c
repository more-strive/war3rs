
void FUN_6f2a8ca0(int *param_1)

{
  undefined4 *in_ECX;
  int *piVar1;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8d0ee8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f0a0b80(param_1,0,0);
  local_8 = 0;
  *in_ECX = CTitle::vftable;
  in_ECX[0x2d] = CTitle::vftable;
  if (param_1 == (int *)0x0) {
    piVar1 = (int *)0x0;
  }
  else {
    piVar1 = param_1 + 0x2d;
  }
  FUN_6f0bd750(piVar1,1);
  (**(code **)(*param_1 + 8))(0x40060064,1);
  (**(code **)(*param_1 + 8))(0x400500c8,1);
  FUN_6f0a9560(0);
  FUN_6f0bd8a0(4,in_ECX + 0x2d,4,0,0,1);
  FUN_6f0bd960(0x3f000000);
  FUN_6f0bd7c0(0x3f000000);
  FUN_6f0a9fc0(1);
  FUN_6f0aa2b0(1);
  FUN_6f0aa130("Warcraft III");
  ExceptionList = local_10;
  return;
}

