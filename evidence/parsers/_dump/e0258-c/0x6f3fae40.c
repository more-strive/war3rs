
void FUN_6f3fae40(undefined4 param_1)

{
  int iVar1;
  int *in_ECX;
  
  iVar1 = (**(code **)(*in_ECX + 800))(param_1);
  if (iVar1 == 0) {
    if (in_ECX[0x71] == 0) {
      (**(code **)(*in_ECX + 0x340))(param_1,0);
    }
    iVar1 = in_ECX[0xc];
    if (iVar1 == 0) {
      iVar1 = FUN_6f038ae0();
    }
    FUN_6f673b30();
    FUN_6f674f80(0xd0191,param_1,&DAT_6fbb81d4,0);
    FUN_6f674f80(0xd0183,param_1,&DAT_6fbb81d4,0);
    FUN_6f674f80(0xd0182,param_1,&DAT_6fbb81d4,0);
    FUN_6f6747f0(0xd0151);
    FUN_6f674f80(0xd0171,param_1,&DAT_6fbe7270,0);
    FUN_6f675070(5);
    *(uint *)(iVar1 + 0x5c) = *(uint *)(iVar1 + 0x5c) | 2;
    return;
  }
  FUN_6f3faf20(param_1);
  return;
}

