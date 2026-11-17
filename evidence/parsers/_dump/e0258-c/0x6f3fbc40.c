
void FUN_6f3fbc40(int param_1,int param_2)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int *in_ECX;
  
  if ((in_ECX[8] & 0x40000000U) == 0) {
    in_ECX[0x6f] = -1;
    in_ECX[0x6e] = -1;
  }
  FUN_6f3d81f0();
  iVar1 = param_1;
  if ((param_1 != 0) && (in_ECX[0x71] == 0)) {
    (**(code **)(*in_ECX + 0x340))(param_1,0);
  }
  in_ECX[0x67] = 0;
  iVar3 = in_ECX[0xc];
  if (iVar3 == 0) {
    iVar3 = FUN_6f038ae0();
  }
  FUN_6f675070(0);
  FUN_6f6747f0(0xd0166);
  FUN_6f6747f0(0xd014a);
  FUN_6f6747f0(0xd0148);
  FUN_6f6747f0(0xd0152);
  iVar2 = param_2;
  if (iVar1 == 0) {
    FUN_6f674d50(0xd0161,0xd0032,param_2);
    param_1 = *(int *)(iVar2 + 0x14);
    param_2 = *(int *)(iVar2 + 0x10);
    FUN_6f6749f0(0xd016e,&param_2,&param_1,&DAT_6fbb81d4,0);
  }
  else {
    FUN_6f674f80(0xd0191,iVar1,&DAT_6fbb81d4,0);
    FUN_6f674f80(0xd0183,iVar1,&DAT_6fbb81d4,0);
    FUN_6f674f80(0xd0182,iVar1,&DAT_6fbb81d4,0);
    FUN_6f6747f0(0xd0151);
    FUN_6f674f80(0xd0171,iVar1,&DAT_6fbe7270,0);
  }
  if (((in_ECX[8] & 0x40000000U) != 0) || ((*(byte *)(iVar3 + 0x5c) & 4) != 0)) {
    FUN_6f6747f0(0xd0150);
  }
  FUN_6f6747f0(0xd014c);
  FUN_6f6747f0(0xd014e);
  FUN_6f6747f0(0xd0178);
  FUN_6f675070(5);
  return;
}

