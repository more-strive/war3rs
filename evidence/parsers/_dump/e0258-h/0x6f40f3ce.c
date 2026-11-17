
void FUN_6f40f350(undefined4 param_1,int param_2)

{
  int iVar1;
  int in_ECX;
  
  FUN_6f3d81f0();
  *(undefined4 *)(in_ECX + 0x19c) = 0;
  *(undefined4 *)(in_ECX + 0x1a0) = 0;
  iVar1 = *(int *)(in_ECX + 0x30);
  if (iVar1 == 0) {
    iVar1 = FUN_6f038ae0();
  }
  FUN_6f675070(0);
  FUN_6f6747f0(0xd0166);
  FUN_6f6747f0(0xd0148);
  FUN_6f6747f0(0xd014a);
  FUN_6f6747f0(0xd0152);
  FUN_6f674f80((param_2 != 0) + 0xd0186,param_1,&DAT_6fbb81d4,0);
  FUN_6f674f80(0xd0174,param_1,&DAT_6fbe7270,0);
  if (((*(uint *)(in_ECX + 0x20) & 0x40000000) != 0) || ((*(byte *)(iVar1 + 0x5c) & 4) != 0)) {
    FUN_6f6747f0(0xd0150);
  }
  FUN_6f6747f0(0xd014c);
  FUN_6f6747f0(0xd014e);
  FUN_6f6747f0(0xd0178);
  FUN_6f675070(5);
  return;
}

