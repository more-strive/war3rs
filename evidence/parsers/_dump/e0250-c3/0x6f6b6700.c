
void FUN_6f6b6700(undefined4 param_1,undefined4 *param_2,undefined4 param_3)

{
  int iVar1;
  int in_ECX;
  undefined4 local_c;
  undefined4 local_8;
  
  local_8 = *(undefined4 *)(in_ECX + 0x8c);
  local_c = *(undefined4 *)(in_ECX + 0x54);
  iVar1 = FUN_6f773bf0(param_1,*param_2,param_2[1],param_2[2],&local_c,0xd019c,in_ECX,&local_8,
                       param_3);
  if (iVar1 == 0) {
    FUN_6f18cb00();
  }
  return;
}

